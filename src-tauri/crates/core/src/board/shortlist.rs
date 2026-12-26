//! The few pull requests that the icon in the menu bar lists.

use crate::model::{Inbox, Settings, Timestamp};
use crate::outlet::Shortlist;

pub(crate) fn build(_inbox: &Inbox, settings: &Settings, _now: Timestamp) -> Option<Shortlist> {
    settings.tray_icon.then(Shortlist::default)
}
