// SPDX-FileCopyrightText: 2026 4rtofl
// SPDX-FileCopyrightText: 2026 Suraj Maurya
//
// SPDX-License-Identifier: MIT
// SPDX-License-Identifier: MPL-2.0

//! What Inbox Pulse shows: the hours, threads, saved minutes, commands and automations, and EasyUI's defaults.

use gpui::SharedString;

/// The mail of an hour of the day.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct InboxHourMetric {
    /// The hour, `0..=23`.
    pub hour: u32,
    /// The messages received in it.
    pub received: u32,
    /// The messages replied to in it.
    pub replied: u32,
}

impl InboxHourMetric {
    /// The mail of `hour`.
    pub fn new(hour: u32, received: u32, replied: u32) -> Self {
        Self {
            hour,
            received,
            replied,
        }
    }
}

/// A thread that waits for a reply.
#[derive(Clone, Debug, PartialEq)]
pub struct InboxWaitingThread {
    /// Its id among the threads.
    pub id: SharedString,
    /// Who waits.
    pub sender: SharedString,
    /// How long they have waited, in hours.
    pub wait_hours: f64,
    /// The subject, which shows next to the pointer over the row.
    pub subject: Option<SharedString>,
}

impl InboxWaitingThread {
    /// A thread whose `sender` has waited `wait_hours`.
    pub fn new(id: impl Into<SharedString>, sender: impl Into<SharedString>, wait_hours: f64) -> Self {
        Self {
            id: id.into(),
            sender: sender.into(),
            wait_hours,
            subject: None,
        }
    }

    /// The subject, which shows next to the pointer over the row.
    pub fn subject(mut self, subject: impl Into<SharedString>) -> Self {
        self.subject = Some(subject.into());
        self
    }
}

/// An inbox the pulse card shows, one of those its menu switches between.
#[derive(Clone, Debug, PartialEq)]
pub struct InboxPulseViewData {
    /// Its id among the views.
    pub id: SharedString,
    /// Its name in the card's header and menu.
    pub label: SharedString,
    /// The average time to a reply (`"1h 40m"`).
    pub avg_reply: SharedString,
    /// How the average changed (`"-12%"`).
    pub delta_label: SharedString,
    /// Whether the change is good: green, else red.
    pub delta_positive: bool,
    /// The busiest hours (`"10-11"`), in the middle of the clock while no hour is inspected.
    pub peak_label: SharedString,
    /// The time the needle points at, in hours (`14.5` is 14:30).
    pub now_hour: f64,
    /// The mail of each hour; those left out are empty.
    pub hours: Vec<InboxHourMetric>,
    /// The threads that wait for a reply.
    pub waiting_threads: Vec<InboxWaitingThread>,
    /// The days in a row the inbox was emptied.
    pub streak_days: u32,
}

impl InboxPulseViewData {
    /// A view with nothing in it, its change good and its needle at midnight; fill in its fields.
    pub fn new(id: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            avg_reply: SharedString::default(),
            delta_label: SharedString::default(),
            delta_positive: true,
            peak_label: SharedString::default(),
            now_hour: 0.,
            hours: Vec::new(),
            waiting_threads: Vec::new(),
            streak_days: 0,
        }
    }
}

/// The minutes saved in a day.
#[derive(Clone, Debug, PartialEq)]
pub struct InboxSavedDay {
    /// Its id among the days.
    pub id: SharedString,
    /// The letter under its bar.
    pub day: SharedString,
    /// Its name, shown while it is selected.
    pub full_day: SharedString,
    /// The minutes saved.
    pub minutes_saved: f64,
    /// The part of its bar the upper, assisted piece takes, from 0 to 1 (drawn between 0.2 and 0.8).
    pub assisted_ratio: f64,
}

impl InboxSavedDay {
    /// A day with 0.45 of its minutes assisted.
    pub fn new(
        id: impl Into<SharedString>,
        day: impl Into<SharedString>,
        full_day: impl Into<SharedString>,
        minutes_saved: f64,
    ) -> Self {
        Self {
            id: id.into(),
            day: day.into(),
            full_day: full_day.into(),
            minutes_saved,
            assisted_ratio: 0.45,
        }
    }

    /// The part of its bar the upper, assisted piece takes, from 0 to 1 (`0.45`).
    pub fn assisted_ratio(mut self, ratio: f64) -> Self {
        self.assisted_ratio = ratio;
        self
    }
}

/// The icon of an [`InboxCommandAction`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum InboxActionIcon {
    /// Lines of text.
    Summary,
    /// A bolt.
    Zap,
    /// A pencil.
    Draft,
    /// A calendar.
    Calendar,
    /// Sparkles.
    #[default]
    Sparkles,
}

/// A command of the command card.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InboxCommandAction {
    /// Its id among the commands.
    pub id: SharedString,
    /// Its name, which the search filters by.
    pub label: SharedString,
    /// Its icon.
    pub icon: InboxActionIcon,
    /// Its shortcut, shown at the end of the row in place of a chevron.
    pub shortcut: Option<SharedString>,
    /// The number after its name; 0 shows none.
    pub badge_count: u32,
}

impl InboxCommandAction {
    /// A command with sparkles, no shortcut and no number.
    pub fn new(id: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            icon: InboxActionIcon::Sparkles,
            shortcut: None,
            badge_count: 0,
        }
    }

    /// Its icon ([`InboxActionIcon::Sparkles`]).
    pub fn icon(mut self, icon: InboxActionIcon) -> Self {
        self.icon = icon;
        self
    }

    /// Its shortcut, shown at the end of the row. It is only shown: the keys are the app's to bind.
    pub fn shortcut(mut self, shortcut: impl Into<SharedString>) -> Self {
        self.shortcut = Some(shortcut.into());
        self
    }

    /// The number after its name.
    pub fn badge_count(mut self, count: u32) -> Self {
        self.badge_count = count;
        self
    }
}

/// The icon of an [`InboxAutomationItem`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum InboxAutomationIcon {
    /// An archive box.
    #[default]
    Archive,
    /// An alarm clock.
    Alarm,
}

/// An automation with its switch.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InboxAutomationItem {
    /// Its id among the automations.
    pub id: SharedString,
    /// Its name.
    pub title: SharedString,
    /// The line under its name, drawn in capitals.
    pub subtitle: SharedString,
    /// Its icon.
    pub icon: InboxAutomationIcon,
    /// Whether it is on.
    pub enabled: bool,
}

impl InboxAutomationItem {
    /// An automation with an archive box.
    pub fn new(
        id: impl Into<SharedString>,
        title: impl Into<SharedString>,
        subtitle: impl Into<SharedString>,
        enabled: bool,
    ) -> Self {
        Self {
            id: id.into(),
            title: title.into(),
            subtitle: subtitle.into(),
            icon: InboxAutomationIcon::Archive,
            enabled,
        }
    }

    /// Its icon ([`InboxAutomationIcon::Archive`]).
    pub fn icon(mut self, icon: InboxAutomationIcon) -> Self {
        self.icon = icon;
        self
    }
}

/// `DEFAULT_HOURS_PRIMARY`: the received and the replied of each hour.
const PRIMARY: [(u32, u32); 24] = [
    (1, 1),
    (0, 0),
    (0, 0),
    (0, 0),
    (0, 0),
    (2, 1),
    (4, 3),
    (7, 5),
    (10, 7),
    (12, 9),
    (15, 11),
    (16, 11),
    (13, 9),
    (12, 8),
    (11, 7),
    (7, 5),
    (4, 3),
    (2, 2),
    (1, 1),
    (1, 1),
    (0, 0),
    (0, 0),
    (0, 0),
    (0, 0),
];

/// JavaScript's `Math.round`: halves go up.
pub(super) fn js_round(value: f64) -> f64 {
    (value + 0.5).floor()
}

fn primary_hours() -> Vec<InboxHourMetric> {
    (0..)
        .zip(PRIMARY)
        .map(|(hour, (received, replied))| InboxHourMetric::new(hour, received, replied))
        .collect()
}

/// `DEFAULT_HOURS_TEAM`: a little less mail in the working hours.
pub(super) fn team_hours() -> Vec<InboxHourMetric> {
    primary_hours()
        .into_iter()
        .map(|metric| {
            if !(8..=17).contains(&metric.hour) {
                return metric;
            }
            InboxHourMetric {
                hour: metric.hour,
                received: (js_round(metric.received as f64 * 0.85) as u32).max(2),
                replied: (js_round(metric.replied as f64 * 0.9) as u32).max(1),
            }
        })
        .collect()
}

/// EasyUI's `DEFAULT_INBOX_VIEWS`: "Inbox pulse" and "Priority triage".
pub fn default_inbox_views() -> Vec<InboxPulseViewData> {
    vec![
        InboxPulseViewData {
            avg_reply: "1h 40m".into(),
            delta_label: "-12%".into(),
            peak_label: "10-11".into(),
            now_hour: 14.5,
            hours: primary_hours(),
            waiting_threads: vec![
                InboxWaitingThread::new("dana", "Dana Lee", 4.2).subject("Q4 enterprise renewal pricing"),
                InboxWaitingThread::new("ines", "Ines Park", 2.6).subject("Design systems review notes"),
                InboxWaitingThread::new("rui", "Rui Ortega", 1.1).subject("API webhook staging key"),
            ],
            streak_days: 6,
            ..InboxPulseViewData::new("inbox-pulse", "Inbox pulse")
        },
        InboxPulseViewData {
            avg_reply: "52m".into(),
            delta_label: "-19%".into(),
            peak_label: "09-10".into(),
            now_hour: 14.5,
            hours: team_hours(),
            waiting_threads: vec![
                InboxWaitingThread::new("maya", "Maya Chen", 3.1).subject("SSO SAML certificate rotation"),
                InboxWaitingThread::new("leo", "Leo Vance", 1.8).subject("Workspace seat transfer"),
                InboxWaitingThread::new("nora", "Nora Patel", 0.7).subject("SOC2 report download link"),
            ],
            streak_days: 6,
            ..InboxPulseViewData::new("support-triage", "Priority triage")
        },
    ]
}

/// EasyUI's `DEFAULT_WEEKLY_SAVED_DAYS`: Monday to Sunday.
pub fn default_weekly_saved_days() -> Vec<InboxSavedDay> {
    [
        ("mon", "M", "Monday", 16., 0.45),
        ("tue", "T", "Tuesday", 21., 0.48),
        ("wed", "W", "Wednesday", 26., 0.38),
        ("thu", "T", "Thursday", 19., 0.5),
        ("fri", "F", "Friday", 36., 0.46),
        ("sat", "S", "Saturday", 8., 0.5),
        ("sun", "S", "Sunday", 4., 0.5),
    ]
    .into_iter()
    .map(|(id, day, full_day, minutes, assisted)| {
        InboxSavedDay::new(id, day, full_day, minutes).assisted_ratio(assisted)
    })
    .collect()
}

/// EasyUI's `DEFAULT_INBOX_ACTIONS`: summarize, catch up, draft and find a time.
pub fn default_inbox_actions() -> Vec<InboxCommandAction> {
    vec![
        InboxCommandAction::new("summarize", "Summarize thread")
            .icon(InboxActionIcon::Summary)
            .shortcut("⌘S"),
        InboxCommandAction::new("catch-up", "Catch me up")
            .icon(InboxActionIcon::Zap)
            .badge_count(1),
        InboxCommandAction::new("draft", "Draft a response")
            .icon(InboxActionIcon::Draft)
            .shortcut("⌘R"),
        InboxCommandAction::new("meeting", "Find a meeting time")
            .icon(InboxActionIcon::Calendar)
            .shortcut("⌘M"),
    ]
}

/// EasyUI's `DEFAULT_INBOX_AUTOMATIONS`: archiving newsletters, on, and snoozing until a reply, off.
pub fn default_inbox_automations() -> Vec<InboxAutomationItem> {
    vec![
        InboxAutomationItem::new(
            "archive-newsletters",
            "Archive newsletters",
            "214 ARCHIVED THIS WEEK",
            true,
        ),
        InboxAutomationItem::new("snooze-until-reply", "Snooze until reply", "3 THREADS WAITING", false)
            .icon(InboxAutomationIcon::Alarm),
    ]
}
