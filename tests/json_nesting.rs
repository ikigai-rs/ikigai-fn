use ikigai_fn::json::{check_nesting, NestingError};
use serde_json::Value;

#[test]
fn json_nesting_vectors() {
    let vectors: Value = serde_json::from_str(include_str!("vectors/json_nesting.json")).unwrap();
    let cases = vectors["cases"].as_array().unwrap();
    assert!(!cases.is_empty());
    for case in cases {
        let number = |key: &str| usize::try_from(case[key].as_u64().unwrap()).unwrap();
        let mut input = case["input"].as_str().unwrap().to_owned();
        if case.get("count").is_some() {
            let count = number("count");
            input = case["open"].as_str().unwrap().repeat(count)
                + &input
                + &case["close"].as_str().unwrap().repeat(count);
        }
        let limit = number("limit");
        let expected = match case["error"].as_str() {
            None => Ok(number("peak")),
            Some("too_deep") => Err(NestingError::TooDeep {
                depth: number("depth"),
                limit,
            }),
            Some("incomplete") => Err(NestingError::Incomplete),
            Some("unexpected_close") => Err(NestingError::UnexpectedClose),
            other => panic!("Unknown error {other:?}"),
        };
        assert_eq!(check_nesting(input.as_bytes(), limit), expected, "{case}");
    }
}

#[test]
fn refusal_names_the_first_excess_depth_and_limit() {
    let error = check_nesting(b"[[[[", 2).unwrap_err();
    assert_eq!(
        error.to_string(),
        "JSON nesting reaches depth 3. The maximum depth is 2."
    );
}

#[test]
fn other_refusals_explain_the_problem_in_words() {
    assert_eq!(
        check_nesting(b"[", 1).unwrap_err().to_string(),
        "The JSON input is incomplete."
    );
    assert_eq!(
        check_nesting(b"]", 1).unwrap_err().to_string(),
        "The JSON input closes an array or object when none is open."
    );
}
