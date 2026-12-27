//! Reminders by EventKit.

use std::sync::mpsc;
use std::time::Duration;

use block2::RcBlock;
use objc2::rc::Retained;
use objc2::runtime::Bool;
use objc2_event_kit::{EKAuthorizationStatus, EKCalendar, EKEntityType, EKEventStore, EKReminder};
use objc2_foundation::{NSBundle, NSError, NSString, ns_string};

use super::{Fault, Pick};

/// How long the person may take to answer the system's question.
const PATIENCE: Duration = Duration::from_secs(300);

/// The store, once the person lets Nimbra in: asked the first time.
fn store() -> Result<Retained<EKEventStore>, Fault> {
    // Asking without a reason to show ends the app (a build run outside its bundle).
    NSBundle::mainBundle()
        .objectForInfoDictionaryKey(ns_string!("NSRemindersFullAccessUsageDescription"))
        .ok_or(Fault::NotAllowed)?;
    // SAFETY: a class method without state, and a plain initializer.
    let (status, store) = unsafe {
        (
            EKEventStore::authorizationStatusForEntityType(EKEntityType::Reminder),
            EKEventStore::new(),
        )
    };
    if status == EKAuthorizationStatus::FullAccess {
        return Ok(store);
    }
    if status != EKAuthorizationStatus::NotDetermined {
        return Err(Fault::NotAllowed);
    }
    let (said, says) = mpsc::channel();
    let block = RcBlock::new(move |granted: Bool, _: *mut NSError| {
        said.send(granted.as_bool()).ok();
    });
    // SAFETY: EventKit copies the block, and `store` outlives the wait.
    unsafe { store.requestFullAccessToRemindersWithCompletion(RcBlock::as_ptr(&block)) };
    match says.recv_timeout(PATIENCE) {
        Ok(true) => Ok(store),
        _ => Err(Fault::NotAllowed),
    }
}

fn pick(list: &EKCalendar) -> Pick {
    // SAFETY: plain properties.
    unsafe {
        Pick {
            value: list.calendarIdentifier().to_string(),
            name: list.title().to_string(),
        }
    }
}

pub fn lists() -> Result<Vec<Pick>, Fault> {
    let store = store()?;
    // SAFETY: read on this thread, from a store of its own.
    let (usual, all) = unsafe {
        (
            store.defaultCalendarForNewReminders(),
            store.calendarsForEntityType(EKEntityType::Reminder),
        )
    };
    let mut picks: Vec<Pick> = usual.iter().map(|list| pick(list)).collect();
    for list in all.iter() {
        // SAFETY: a plain property.
        let takes = unsafe { list.allowsContentModifications() };
        let list = pick(&list);
        if takes && !picks.contains(&list) {
            picks.push(list);
        }
    }
    Ok(picks)
}

pub fn add(title: &str, notes: &str, list: &str) -> Result<(), Fault> {
    let store = store()?;
    // SAFETY: made, filled in and saved on this thread, in the store it belongs to.
    unsafe {
        let list = store
            .calendarWithIdentifier(&NSString::from_str(list))
            .or_else(|| store.defaultCalendarForNewReminders())
            .ok_or(Fault::NoTool)?;
        let reminder = EKReminder::reminderWithEventStore(&store);
        reminder.setTitle(Some(&NSString::from_str(title)));
        reminder.setNotes(Some(&NSString::from_str(notes)));
        reminder.setCalendar(Some(&list));
        store
            .saveReminder_commit_error(&reminder, true)
            .map_err(|error| {
                Fault::Refused(super::super::mcp::shown(
                    &error.localizedDescription().to_string(),
                ))
            })
    }
}
