use domain::{ArgsError, join_args, split_args};

fn strings(args: &[&str]) -> Vec<String> {
    args.iter().map(|&arg| arg.to_owned()).collect()
}

#[test]
fn splits_on_whitespace() {
    assert_eq!(
        split_args("  -n   {path} ").unwrap(),
        strings(&["-n", "{path}"])
    );
}

#[test]
fn quotes_group_words() {
    assert_eq!(
        split_args(r#"--title "my project" 'a "b"' x"y z"w"#).unwrap(),
        strings(&["--title", "my project", r#"a "b""#, "xy zw"])
    );
}

#[test]
fn empty_quotes_are_an_empty_argument() {
    assert_eq!(split_args(r#"a "" b"#).unwrap(), strings(&["a", "", "b"]));
}

#[test]
fn backslashes_are_kept() {
    assert_eq!(
        split_args(r"C:\Tools\x.exe {path}").unwrap(),
        strings(&[r"C:\Tools\x.exe", "{path}"])
    );
}

#[test]
fn an_unclosed_quote_is_an_error() {
    assert_eq!(split_args(r#"a "b"#), Err(ArgsError::UnclosedQuote));
}

#[test]
fn an_empty_line_has_no_arguments() {
    assert!(split_args("   ").unwrap().is_empty());
}

#[test]
fn join_round_trips() {
    let args = strings(&["-n", "my project", "", r#"say "hi""#, "it's", "{path}"]);
    let line = join_args(&args);
    // "it's" contains a single quote, so it is quoted with double quotes.
    assert_eq!(split_args(&line).unwrap(), args);
}
