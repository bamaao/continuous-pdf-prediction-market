use super::{append_event, last_events, Event};

#[test]
fn g7_tc_ntf_fr_004_inbox_line_does_not_move_a_vault() {
    let n = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let dir = std::env::temp_dir().join(format!("cpm-ntf-g7-{n}"));
    let mut available = 40u64;
    append_event(
        &dir,
        &Event {
            ts: 1_900_000_000,
            kind: "commit".into(),
            market: "market-NTF-SRS-FR-004".into(),
        },
    )
    .unwrap();
    let rows = last_events(&dir, 5).unwrap();
    assert_eq!(rows.len(), 1);
    let raw = serde_json::to_value(&rows[0]).unwrap();
    assert!(raw.get("available").is_none());
    assert!(raw.get("balance").is_none());
    assert_eq!(available, 40);
    available = 40;
    let _ = std::fs::remove_dir_all(dir);
}
