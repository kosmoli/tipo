use tipo_syntax::{parse_all, DatumKind};

#[test]
fn parses_nested_lists_and_atoms() {
    let datums = parse_all("(let ((x 1)) (if #t x 0))").unwrap();
    assert_eq!(datums.len(), 1);
    let DatumKind::List(root) = &datums[0].kind else {
        panic!("expected list");
    };
    assert!(matches!(&root[0].kind, DatumKind::Symbol(s) if s == "let"));
}

#[test]
fn parses_quote_and_quasiquote() {
    let datums = parse_all("'(a b) `(a ,x ,@xs)").unwrap();
    assert_eq!(datums.len(), 2);
    assert!(matches!(datums[0].kind, DatumKind::Quote(_)));
    assert!(matches!(datums[1].kind, DatumKind::Quasiquote(_)));
}

#[test]
fn skips_line_and_block_comments() {
    let datums = parse_all("; leading\n#| block # nested |# (a ; trailing\n b)").unwrap();
    assert_eq!(datums.len(), 1);
}

#[test]
fn skips_nested_block_comments() {
    let datums = parse_all("#| outer #| inner |# still outer |# (a)").unwrap();
    assert_eq!(datums.len(), 1);
}

#[test]
fn parses_vectors_and_strings() {
    let datums = parse_all("#(1 #t \"x\") \"line\\nnext\"").unwrap();
    assert_eq!(datums.len(), 2);
    assert!(matches!(datums[0].kind, DatumKind::Vector(_)));
    assert!(matches!(&datums[1].kind, DatumKind::String(s) if s == "line\nnext"));
}

#[test]
fn rejects_unmatched_parentheses() {
    assert!(parse_all("(a b").is_err());
    assert!(parse_all("a b)").is_err());
}

#[test]
fn parses_multiple_top_level_datums() {
    let datums = parse_all("1 #t hello \"world\"").unwrap();
    assert_eq!(datums.len(), 4);
}
