use crate::*;

#[test]
fn test_interpreter() {
    let (words, _) = run("hello");
    let exp = vec![Word::Text("hello".to_string(), TextEffect::None)];
    assert_eq!(words, exp);

    let (words, _) = run("oh{br}hi");
    let exp = vec![
        Word::Text("oh".to_string(), TextEffect::None),
        Word::LineBreak,
        Word::Text("hi".to_string(), TextEffect::None),
    ];
    assert_eq!(words, exp);

    let (words, _) = run("{a = 14}{say a}");
    let exp = vec![Word::Text("14".to_string(), TextEffect::None)];
    assert_eq!(words, exp);

    let (words, _) = run("{say 6 + 7}");
    let exp = vec![Word::Text("13".to_string(), TextEffect::None)];
    assert_eq!(words, exp);

    let (words, _) = run("{say 6 - 9}");
    let exp = vec![Word::Text("-3".to_string(), TextEffect::None)];
    assert_eq!(words, exp);

    let given = r#"{cycle
      - one
      - two
    }"#;
    let (words, _) = run(given);
    let exp = vec![Word::Text("one".to_string(), TextEffect::None)];
    assert_eq!(words, exp);

    let given = r#"{sequence
      - one
      - two
    }"#;
    let (words, _) = run(given);
    let exp = vec![Word::Text("one".to_string(), TextEffect::None)];
    assert_eq!(words, exp);
}

fn run(t: &str) -> (Vec<Word>, State) {
    let mut state = State::default();
    let tokenizer = Tokenizer::new(t);
    let interpreter = Interpreter {
        tokens: tokenizer,
        state: &mut state,
    };
    let words: Vec<_> = interpreter.collect();
    (words, state)
}
