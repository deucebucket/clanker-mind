#![cfg(feature = "experimental-presence")]

//! Black-box checks for reviewed predicate-to-attribute mappings. Examples
//! and source-specific values must not be retained in the saved school.

use clanker_memory::AttributeSchool;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};

static NEXT: AtomicUsize = AtomicUsize::new(0);

fn path(label: &str) -> PathBuf {
    let path = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!(
        "attribute-school-{label}-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ));
    let _ = std::fs::remove_file(&path);
    path
}

fn review(
    school: &mut AttributeSchool,
    source: u64,
    revision: u64,
    subject: &str,
    value: &str,
) -> std::io::Result<bool> {
    let statement = format!("My {subject} is named {value}.");
    let equivalent = format!("My {subject}'s name is {value}.");
    school.review(source, revision, &statement, &equivalent)
}

#[test]
fn distinct_sources_agree_durability_keeps_only_mapping_words() {
    let mut school = AttributeSchool::default();
    assert!(review(&mut school, 11, 1, "boat", "Luna").unwrap());
    assert_eq!(
        school.resolve("named"),
        None,
        "one source cannot generalize"
    );
    assert!(review(&mut school, 12, 1, "canoe", "Mira").unwrap());
    assert_eq!(school.resolve("named"), Some("name"));

    let file = path("durable");
    school.save(&file).unwrap();
    let bytes = std::fs::read(&file).unwrap();
    for private in [
        "My boat is named Luna.",
        "My boat's name is Luna.",
        "My canoe is named Mira.",
        "Luna",
        "Mira",
    ] {
        assert!(
            !bytes
                .windows(private.len())
                .any(|window| window == private.as_bytes()),
            "saved evidence contains example material {private:?}"
        );
    }
    let loaded = AttributeSchool::load(&file).unwrap();
    assert_eq!(loaded.resolve("named"), Some("name"));

    let independent = AttributeSchool::default();
    assert_eq!(independent.resolve("named"), None);
}

#[test]
fn revisions_are_monotonic_replays_are_idempotent_and_equal_conflicts_error() {
    let mut school = AttributeSchool::default();
    assert!(school
        .review(1, 0, "My boat is named Luna.", "My boat's name is Luna.")
        .is_err());
    assert!(school
        .review(1, 1, "My boat is named Luna.", "My boat's name is Luna.")
        .unwrap());
    assert!(!school
        .review(1, 1, "My boat is named Luna.", "My boat's name is Luna.")
        .unwrap());
    assert!(school
        .review(1, 1, "My boat is called Luna.", "My boat's name is Luna.")
        .is_err());
    assert!(school
        .review(1, 0, "My boat is called Luna.", "My boat's name is Luna.")
        .is_err());
    assert!(school
        .review(1, 2, "My boat is called Luna.", "My boat's name is Luna.")
        .unwrap());
    assert!(
        !review(&mut school, 1, 1, "boat", "Luna").unwrap(),
        "older positive revision is stale"
    );
    assert!(!school.withdraw(1, 1).unwrap(), "older withdrawal is stale");
    assert_eq!(school.resolve("named"), None);
    assert_eq!(
        school.resolve("called"),
        None,
        "a corrected single source stays private"
    );

    assert!(school
        .review(2, 1, "My kayak is called Sol.", "My kayak's name is Sol.")
        .unwrap());
    assert_eq!(school.resolve("called"), Some("name"));
}

#[test]
fn conflicting_consensus_correction_and_withdrawal_leave_tombstones() {
    let mut school = AttributeSchool::default();
    assert!(review(&mut school, 21, 1, "boat", "Luna").unwrap());
    assert!(review(&mut school, 22, 1, "canoe", "Mira").unwrap());
    assert_eq!(school.resolve("named"), Some("name"));

    assert!(school
        .review(21, 2, "My boat is named Luna.", "My boat's color is Luna.")
        .unwrap());
    assert_eq!(school.resolve("named"), None, "split votes do not resolve");
    assert!(school
        .review(
            22,
            2,
            "My canoe is named Mira.",
            "My canoe's color is Mira."
        )
        .unwrap());
    assert_eq!(school.resolve("named"), Some("color"));

    assert!(school.withdraw(22, 3).unwrap());
    assert_eq!(school.resolve("named"), None);
    assert!(!school.withdraw(22, 3).unwrap(), "same tombstone replay");
    assert!(
        !review(&mut school, 22, 2, "canoe", "Mira").unwrap(),
        "stale vote replay"
    );
    assert!(school
        .review(22, 3, "My canoe is named Mira.", "My canoe's name is Mira.")
        .is_err());
    assert!(school.withdraw(22, 0).is_err());
    assert_eq!(
        school.resolve("named"),
        None,
        "withdrawn evidence cannot return"
    );
}

#[test]
fn invalid_and_ambiguous_examples_are_not_retained() {
    let mut school = AttributeSchool::default();
    for (statement, equivalent) in [
        ("My boat is named Luna", "My boat's name is Luna."),
        (
            "My boat is named Luna. My canoe is named Mira.",
            "My boat's name is Luna.",
        ),
        ("My boat is not named Luna.", "My boat's name is Luna."),
        ("My boat might be named Luna.", "My boat's name is Luna."),
        ("My boat is named the Luna.", "My boat's name is the Luna."),
        ("My boat is named Luna.", "My boat's name is Mira."),
        ("My boat is named Luna.", "My canoe's name is Luna."),
        ("My boat is named Luna.", "Your boat's name is Luna."),
        ("My boat is named Luna.", "My boat's name was Luna."),
    ] {
        assert!(
            school.review(31, 1, statement, equivalent).is_err(),
            "{statement:?} / {equivalent:?}"
        );
    }
    assert_eq!(school.resolve("named"), None);
    assert_eq!(school.resolve("color"), None);
}

#[test]
fn truncated_and_corrupt_files_return_errors_without_partial_school() {
    let mut school = AttributeSchool::default();
    review(&mut school, 41, 1, "boat", "Luna").unwrap();
    review(&mut school, 42, 1, "canoe", "Mira").unwrap();
    let file = path("corrupt");
    school.save(&file).unwrap();
    let saved = std::fs::read(&file).unwrap();
    assert!(saved.len() > 2);

    std::fs::write(&file, &saved[..saved.len() / 2]).unwrap();
    assert!(AttributeSchool::load(&file).is_err());
    std::fs::write(&file, b"not an attribute school").unwrap();
    assert!(AttributeSchool::load(&file).is_err());
}

#[test]
fn stale_snapshot_conflicting_writer_and_damaged_destination_cannot_overwrite() {
    let file = path("successor");
    let mut live = AttributeSchool::default();
    for (id, subject) in [(u64::MAX, "jacket"), (1, "island")] {
        review(&mut live, id, 1, subject, "Jade").unwrap();
    }
    live.save(&file).unwrap();
    let mut old = AttributeSchool::load(&file).unwrap();
    live.withdraw(u64::MAX, u64::MAX).unwrap();
    live.save(&file).unwrap();
    let current = std::fs::read(&file).unwrap();
    assert!(old.save(&file).is_err());
    review(&mut old, u64::MAX, u64::MAX, "skiff", "Azul").unwrap();
    assert!(old.save(&file).is_err());
    assert!(AttributeSchool::default().save(&file).is_err());
    assert_eq!(std::fs::read(&file).unwrap(), current);
    let mut restored = AttributeSchool::load(&file).unwrap();
    assert!(!review(&mut restored, u64::MAX, 1, "jacket", "Jade").unwrap());
    assert_eq!(restored.resolve("named"), None);

    for cut in 0..current.len() {
        std::fs::write(&file, &current[..cut]).unwrap();
        assert!(AttributeSchool::load(&file).is_err());
    }
    for i in 0..current.len() {
        let mut damaged = current.clone();
        damaged[i] ^= 1;
        std::fs::write(&file, &damaged).unwrap();
        assert!(AttributeSchool::load(&file).is_err());
        assert!(live.save(&file).is_err());
        assert_eq!(std::fs::read(&file).unwrap(), damaged);
    }
}

#[test]
fn review_order_and_example_values_leave_identical_files_after_repeated_restarts() {
    let first = path("ordered");
    let second = path("reversed");
    for (file, backwards) in [(&first, false), (&second, true)] {
        let mut school = AttributeSchool::default();
        for i in 0..96 {
            let id = if backwards { 95 - i } else { i };
            let subject = ["apple", "pear", "berry", "kiwi"][id as usize % 4];
            let value = if backwards { "Jonquil" } else { "Russet" };
            if id % 7 == 0 {
                school.withdraw(id, 5).unwrap();
                assert!(!review(&mut school, id, 4, subject, value).unwrap());
            } else {
                if !backwards {
                    school.withdraw(id, 2).unwrap();
                }
                review(&mut school, id, 3, subject, value).unwrap();
            }
            if i % 12 == 11 {
                school.save(file).unwrap();
                school = AttributeSchool::load(file).unwrap();
            }
        }
        assert_eq!(school.resolve("named"), Some("name"));
    }
    assert_eq!(
        std::fs::read(first).unwrap(),
        std::fs::read(second).unwrap()
    );
}

#[test]
fn duplicate_subjects_do_not_form_independent_support() {
    let mut school = AttributeSchool::default();
    for id in 0..64 {
        review(&mut school, id, 1, "studio", "Oak").unwrap();
        assert_eq!(school.resolve("named"), None);
    }
    review(&mut school, 62, 2, "harbor", "Oak").unwrap();
    assert_eq!(school.resolve("named"), Some("name"));
    school.withdraw(62, 3).unwrap();
    assert_eq!(school.resolve("named"), None);
}
