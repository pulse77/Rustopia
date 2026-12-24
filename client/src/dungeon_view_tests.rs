use super::*;

fn member(net_id: u8, local: bool) -> Member {
    Member { net_id, name: "Ann".into(), local, health: 255, lives: 3 }
}

#[test]
fn the_panel_lists_others_only_when_opened() {
    let alone = panel(&[member(1, true)], true);
    assert!(alone.others.is_empty() && alone.arrow.is_none());
    assert_eq!((alone.souls, alone.main), ([8., 18., 160., 34.], [8., 62., 78., 78.]));
    assert_eq!(alone.backpack, [8., 212., 70., 70.]);
    let all = [member(1, true), member(2, false), member(3, false)];
    assert!(panel(&all, false).others.is_empty() && panel(&all, false).arrow.is_some());
    assert_eq!(panel(&all, true).others, [[106., 62., 70., 70.], [181., 62., 70., 70.]]);
}

#[test]
fn names_and_numbers_are_written_plainly() {
    assert_eq!(plain("`2Ann`` B`"), "Ann B");
    assert_eq!([0, 999, 1000, -1_234_567].map(thousands), ["0", "999", "1,000", "-1,234,567"]);
    assert_eq!(thousands(i32::MIN), "-2,147,483,648");
}

#[test]
fn abilities_are_read_from_their_file() {
    let xml = r#"<Buffs>
        <Buff Name="Bolt" Type="FireProjectile">
            <Set name="timeoutMilliseconds">500</Set>
            <Set name="particleType">"Fx|Gx"</Set>
            <Set name="abilitySlot">"Weapon"</Set>
        </Buff>
        <Buff Name="Both" Type="Group"><SubBuffs>Bolt, Speed</SubBuffs><Set name="Temporary">true</Set></Buff>
        <Buff Type="Nameless"/>
        <Other Name="No"/>
    </Buffs>"#;
    let all = read_abilities(xml).unwrap();
    assert_eq!(all.keys().collect::<Vec<_>>(), ["Bolt", "Both"]);
    let Kind::Fire { reload, effects } = &all["Bolt"].kind else { panic!("it fires") };
    assert_eq!((*reload, effects.as_slice()), (Duration::from_millis(500), &["Fx".to_owned(), "Gx".into()][..]));
    assert_eq!(all["Bolt"].slot.as_deref(), Some("Weapon"));
    assert!(all["Both"].temporary && matches!(all["Both"].kind, Kind::Other));
    assert_eq!(all["Both"].parts, ["Bolt", "Speed"]);
    assert!(read_abilities("<Buffs><Buff>").is_err());
}
