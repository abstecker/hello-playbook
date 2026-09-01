use hello_playbook::yell;

#[test]
fn yell_raises_the_voice() {
    assert_eq!(yell("ada"), "HELLO, ADA!");
}
