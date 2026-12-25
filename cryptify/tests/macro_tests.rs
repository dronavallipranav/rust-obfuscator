//integration tests testing whole crate
#[test]
fn test_encrypt_macro() {
    let decrypted: String = cryptify::encrypt_string!("Hello World");
    assert_eq!("Hello World", decrypted);
}

#[test]
fn test_encrypt_macro_non_ascii() {
    assert_eq!("héllo → 日本 🦀", cryptify::encrypt_string!("héllo → 日本 🦀"));
}

#[test]
fn test_flow_macro() {
    //manually test for now with cargo expand
    cryptify::flow_stmt!();
    assert_eq!(1, 1);
}
