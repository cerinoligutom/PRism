use super::super::labels::{entry_label, escape, submenu_label};
use super::super::*;

fn short(title: &str, end: Option<&str>, dot: bool) -> Entry {
    Entry {
        choice: Choice::Open(None),
        icon: Icon::Reply,
        title: title.to_string(),
        dot,
        detail: Detail::Short {
            end: end.map(str::to_string),
            tip: None,
        },
    }
}

fn full(title: &str, reason: &str, place: &str, dot: bool) -> Entry {
    Entry {
        choice: Choice::Open(None),
        icon: Icon::Reply,
        title: title.to_string(),
        dot,
        detail: Detail::Full {
            reason: reason.to_string(),
            place: place.to_string(),
        },
    }
}

#[test]
fn the_label_table_matches_each_system() {
    let end = Some("web #482");
    let cases = [
        (
            System::Windows,
            short("Cache GraphQL answers", end, true),
            "Cache GraphQL answers\tnew · web #482",
        ),
        (
            System::Linux,
            short("Cache GraphQL answers", end, true),
            "Cache GraphQL answers · new · web #482",
        ),
        (
            System::Windows,
            short("Cache GraphQL answers", end, false),
            "Cache GraphQL answers\tweb #482",
        ),
        (
            System::Linux,
            short("Cache GraphQL answers", end, false),
            "Cache GraphQL answers · web #482",
        ),
        (
            System::Windows,
            full(
                "Cache GraphQL answers",
                "ada replied in auth.rs:42",
                "acme/web #482",
                true,
            ),
            "Cache GraphQL answers\tnew · ada replied in auth.rs:42 · acme/web #482",
        ),
        (
            System::Linux,
            full(
                "Cache GraphQL answers",
                "ada replied in auth.rs:42",
                "acme/web #482",
                true,
            ),
            "Cache GraphQL answers · new · ada replied in auth.rs:42 · acme/web #482",
        ),
        (
            System::Windows,
            full(
                "Cache GraphQL answers",
                "ada replied in auth.rs:42",
                "acme/web #482",
                false,
            ),
            "Cache GraphQL answers\tada replied in auth.rs:42 · acme/web #482",
        ),
        (
            System::Linux,
            full(
                "Cache GraphQL answers",
                "ada replied in auth.rs:42",
                "acme/web #482",
                false,
            ),
            "Cache GraphQL answers · ada replied in auth.rs:42 · acme/web #482",
        ),
    ];
    for (system, entry, expected) in cases {
        assert_eq!(entry_label(system, &entry), expected, "{system:?}");
    }
}

#[test]
fn without_a_dot_or_an_end_nothing_follows() {
    for system in [System::Windows, System::Linux] {
        assert_eq!(
            entry_label(system, &short("Cache GraphQL answers", None, false)),
            "Cache GraphQL answers"
        );
    }
    assert_eq!(
        entry_label(System::Windows, &short("Cache GraphQL answers", None, true)),
        "Cache GraphQL answers\tnew"
    );
    assert_eq!(
        entry_label(System::Linux, &short("Cache GraphQL answers", None, true)),
        "Cache GraphQL answers · new"
    );
}

#[test]
fn titles_reasons_and_places_are_cut_to_fit() {
    let title = "t".repeat(70);
    let reason = "r".repeat(70);
    let place = format!("{} #482", "p".repeat(50));
    let cut_title = format!("{}…", "t".repeat(49));
    let cut_reason = format!("{}…", "r".repeat(59));
    let cut_place = format!("{}… #482", "p".repeat(39));
    assert_eq!(cut_title.chars().count(), 50);
    assert_eq!(cut_reason.chars().count(), 60);
    assert_eq!(cut_place.rsplit_once(" #").unwrap().0.chars().count(), 40);

    assert_eq!(
        entry_label(System::Windows, &full(&title, &reason, &place, false)),
        format!("{cut_title}\t{cut_reason} · {cut_place}")
    );
    assert_eq!(
        entry_label(System::Linux, &full(&title, &reason, &place, false)),
        format!("{cut_title} · {cut_reason} · {cut_place}")
    );
    assert_eq!(
        entry_label(System::Windows, &short(&title, Some("web #482"), false)),
        format!("{cut_title}\tweb #482")
    );
}

#[test]
fn exactly_the_allowed_length_is_not_cut() {
    let title = "a".repeat(50);
    assert_eq!(
        entry_label(System::Windows, &short(&title, None, false)),
        title
    );

    let longer = "a".repeat(51);
    assert_eq!(
        entry_label(System::Windows, &short(&longer, None, false)),
        format!("{}…", "a".repeat(49))
    );
    let at_a_space = format!("{} and more", "a".repeat(48));
    assert_eq!(
        entry_label(System::Windows, &short(&at_a_space, None, false)),
        format!("{}…", "a".repeat(48))
    );

    let reason = "r".repeat(60);
    assert_eq!(
        entry_label(System::Windows, &full("T", &reason, "acme/web #482", false)),
        format!("T\t{reason} · acme/web #482")
    );
    let longer = "r".repeat(61);
    assert_eq!(
        entry_label(System::Windows, &full("T", &longer, "acme/web #482", false)),
        format!("T\t{}… · acme/web #482", "r".repeat(59))
    );

    let prefix = "p".repeat(40);
    let place = format!("{prefix} #482");
    assert_eq!(
        entry_label(System::Windows, &full("T", "r", &place, false)),
        format!("T\tr · {place}")
    );
    let longer = format!("{}p #482", "p".repeat(40));
    assert_eq!(
        entry_label(System::Windows, &full("T", "r", &longer, false)),
        format!("T\tr · {}… #482", "p".repeat(39))
    );
}

#[test]
fn escaping_stays_as_it_is() {
    assert_eq!(escape(System::MacOs, "Fix R&D _round_"), "Fix R&D _round_");
    assert_eq!(
        escape(System::Linux, "Fix R&D _round_"),
        "Fix R&D __round__"
    );
    assert_eq!(
        escape(System::Windows, "Fix R&D _round_"),
        "Fix R&&D _round_"
    );

    let title = "Fix R&D totals & _round_ them";
    let reason = "ada replied in R&D.rs:42";
    assert_eq!(
        entry_label(System::Windows, &full(title, reason, "acme/web #482", true)),
        "Fix R&&D totals && _round_ them\tnew · ada replied in R&&D.rs:42 · acme/web #482"
    );
    assert_eq!(
        entry_label(System::Linux, &full(title, reason, "acme/web #482", true)),
        "Fix R&D totals & __round__ them · new · ada replied in R&D.rs:42 · acme/web #482"
    );
    assert_eq!(
        entry_label(System::Linux, &short("Fix R&D", Some("R&D_1 #2"), false)),
        "Fix R&D · R&D__1 #2"
    );
    assert_eq!(
        entry_label(System::Windows, &short("Fix R&D", Some("R&D_1 #2"), false)),
        "Fix R&&D\tR&&D_1 #2"
    );
}

#[test]
fn submenu_labels_keep_their_counts_and_escaping() {
    let submenu = Submenu {
        icon: None,
        title: "Needs your review".to_string(),
        count: Some(8),
        items: Vec::new(),
    };
    assert_eq!(
        submenu_label(System::Windows, &submenu),
        "Needs your review\t8"
    );
    assert_eq!(
        submenu_label(System::Linux, &submenu),
        "Needs your review (8)"
    );
    let no_count = Submenu {
        count: None,
        ..submenu
    };
    assert_eq!(
        submenu_label(System::Windows, &no_count),
        "Needs your review"
    );
    assert_eq!(submenu_label(System::Linux, &no_count), "Needs your review");

    let escaped = Submenu {
        icon: None,
        title: "R&D_notes".to_string(),
        count: Some(8),
        items: Vec::new(),
    };
    assert_eq!(submenu_label(System::Windows, &escaped), "R&&D_notes\t8");
    assert_eq!(submenu_label(System::Linux, &escaped), "R&D__notes (8)");
}
