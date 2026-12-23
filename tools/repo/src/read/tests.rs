use super::*;

#[test]
fn a_text_mentions_old_and_new_ids_and_no_loose_word() {
    let text = "D-61 design-61 Q-4 question-4 RQ-2 req-3 ADR-0011 adr-11 S-16 TT-1\nphase-2 utf-8 x-1 R-20261218-30 D-70-2";
    let found: Vec<String> = mentions(text, &Ids::standard())
        .into_iter()
        .map(|m| m.id)
        .collect();
    let want = "D-61 design-61 Q-4 question-4 RQ-2 req-3 ADR-0011 adr-11 S-16 TT-1 D-70";
    assert_eq!(found.join(" "), want);
}

#[test]
fn a_header_id_of_either_form_is_defined_but_a_message_is_not() {
    let ids = Ids::standard();
    for id in ["D-2", "design-2", "adr-11", "ADR-0011", "req-1"] {
        let text = format!("---\nid: \"{id}\"\n---\n# x\n");
        assert_eq!(defines_of(&text, &ids).len(), 1, "{id}");
    }
    assert!(defines_of("---\nid: \"msg-20261218-3\"\n---\n", &ids).is_empty());
}
