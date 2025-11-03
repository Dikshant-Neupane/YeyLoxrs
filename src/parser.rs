use crate::tokenizer::Token;

pub fn parse(tokens: Vec<Token>) -> String {
    let mut result = String::new();

    for token in tokens {
        result += &token.to_string();
        result += "\n";
    }

    result
}
