use tipo_core::{check, parse_program};

#[test]
fn accepts_handle_produced_by_if() {
    let program =
        parse_program("(let ((x (if #t (new-handle) (new-handle)))) (delete x))").unwrap();
    assert!(check(&program).is_ok());
}

#[test]
fn accepts_handle_produced_by_begin() {
    let program = parse_program("(let ((x (begin (new-handle)))) (delete x))").unwrap();
    assert!(check(&program).is_ok());
}
