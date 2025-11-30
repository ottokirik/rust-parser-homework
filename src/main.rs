use std::fmt;

fn main() {
    let result = parse("(a * b / 151) + c * (5 + 81)");
    // Handle the result in main
    match result {
        Ok(expr) => println!("{:#?}", expr),
        Err(e) => eprintln!("Parsing failed: {}", e),
    }
}

// --- Error Handling ---

#[derive(Debug, PartialEq, Eq)]
enum ParseError {
    UnexpectedToken {
        expected: String,
        found: Option<Token>,
    },
    UnexpectedEndOfInput,
    InvalidNumber(char),
    UnknownCharacter(char),
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            ParseError::UnexpectedToken { expected, found } => {
                let found_str = found
                    .as_ref()
                    .map(|t| format!("{:?}", t))
                    .unwrap_or_else(|| "end of input".to_string());
                write!(f, "Expected {}, but found {}", expected, found_str)
            }
            ParseError::UnexpectedEndOfInput => write!(f, "Unexpected end of input"),
            ParseError::InvalidNumber(c) => write!(f, "Invalid character '{}' in number", c),
            ParseError::UnknownCharacter(c) => write!(f, "Unknown character '{}'", c),
        }
    }
}

// --- Tokenizer ---

const OPERATORS: [char; 4] = ['+', '-', '*', '/'];

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
enum Token {
    ParenOpen,
    ParenClose,
    Operator(char),
    Char(char),
    Number(u32),
}

fn tokenize(input: &str) -> Result<Vec<Token>, ParseError> {
    let mut tokens = Vec::new();
    let mut input_iterator = input.chars().peekable();

    while let Some(c) = input_iterator.next() {
        match c {
            '(' => tokens.push(Token::ParenOpen),
            ')' => tokens.push(Token::ParenClose),
            c if OPERATORS.contains(&c) => tokens.push(Token::Operator(c)),
            c if c.is_alphabetic() => tokens.push(Token::Char(c)),
            c if c.is_numeric() => {
                let mut acc = c.to_digit(10).ok_or(ParseError::InvalidNumber(c))?;

                while let Some(&next_char) = input_iterator.peek() {
                    if next_char.is_numeric() {
                        let digit = next_char
                            .to_digit(10)
                            .ok_or(ParseError::InvalidNumber(next_char))?;
                        acc = acc * 10 + digit;
                        input_iterator.next();
                    } else {
                        break;
                    }
                }
                tokens.push(Token::Number(acc));
            }
            c if c.is_whitespace() => (),
            _ => {
                return Err(ParseError::UnknownCharacter(c));
            }
        }
    }

    Ok(tokens)
}

// --- AST ---

#[allow(dead_code)]
#[derive(Debug)]
enum Expr {
    Number(u32),
    Identifier(char),
    BinaryOp {
        left: Box<Expr>,
        op: char,
        right: Box<Expr>,
    },
}

// --- Parser ---

fn parse(input: &str) -> Result<Expr, ParseError> {
    let tokens = tokenize(input)?;
    let mut parser = Parser::new(&tokens);
    parse_expression(&mut parser)
}

#[derive(Debug)]
struct Parser<'a> {
    tokens: &'a [Token],
    position: usize,
}

impl<'a> Parser<'a> {
    fn new(tokens: &'a [Token]) -> Self {
        Parser {
            tokens,
            position: 0,
        }
    }

    fn peek(&self) -> Option<&'a Token> {
        self.tokens.get(self.position)
    }

    fn consume(&mut self) -> Option<&'a Token> {
        let token = self.tokens.get(self.position);
        if token.is_some() {
            self.position += 1;
        }
        token
    }

    fn expect(&mut self, expected: Token) -> Result<&'a Token, ParseError> {
        match self.peek() {
            Some(token) if *token == expected => Ok(self.consume().unwrap()),
            found => Err(ParseError::UnexpectedToken {
                expected: format!("{:?}", expected),
                found: found.cloned(),
            }),
        }
    }
}

fn parse_expression(parser: &mut Parser) -> Result<Expr, ParseError> {
    let mut expr = parse_term(parser)?;

    while let Some(token) = parser.peek() {
        match token {
            Token::Operator('+') => {
                parser.consume();
                expr = Expr::BinaryOp {
                    left: Box::new(expr),
                    op: '+',
                    right: Box::new(parse_term(parser)?),
                };
            }
            Token::Operator('-') => {
                parser.consume();
                expr = Expr::BinaryOp {
                    left: Box::new(expr),
                    op: '-',
                    right: Box::new(parse_term(parser)?),
                };
            }
            _ => break,
        }
    }

    Ok(expr)
}

fn parse_term(parser: &mut Parser) -> Result<Expr, ParseError> {
    let mut expr = parse_factor(parser)?;

    while let Some(token) = parser.peek() {
        match token {
            Token::Operator('*') => {
                parser.consume();
                expr = Expr::BinaryOp {
                    left: Box::new(expr),
                    op: '*',
                    right: Box::new(parse_factor(parser)?),
                };
            }
            Token::Operator('/') => {
                parser.consume();
                expr = Expr::BinaryOp {
                    left: Box::new(expr),
                    op: '/',
                    right: Box::new(parse_factor(parser)?),
                };
            }
            _ => break,
        }
    }

    Ok(expr)
}

fn parse_factor(parser: &mut Parser) -> Result<Expr, ParseError> {
    let token = parser.consume().ok_or(ParseError::UnexpectedEndOfInput)?;

    match token {
        Token::Number(num) => Ok(Expr::Number(*num)),
        Token::Char(c) => Ok(Expr::Identifier(*c)),
        Token::ParenOpen => {
            let expr = parse_expression(parser)?;
            parser.expect(Token::ParenClose)?;
            Ok(expr)
        }
        _ => Err(ParseError::UnexpectedToken {
            expected: "Number, Identifier, or ParenOpen".to_string(),
            found: Some(*token),
        }),
    }
}
