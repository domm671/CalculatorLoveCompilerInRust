// [CalculatorLoveCompiler is a cpp project Made in VectorizeOrz,
// but i rewrite it in rust for learning purpose]

/* eg. 
1+5*3 
-13/5+2*7+8
(1+3)*(1024-1024)
18/(-3+9)
123/0
*/

/* EBNF Grammar
<Expr> ::= <AddSubExpr>                                     Priority |  LOW
<AddSubExpr> ::= <MulDivExpr> {('+'|'-') <MulDivExpr>}               |
<MulDivExpr> ::= <PrimaryExpr> {('*'|'/') <PrimaryExpr>}             |
<PrimaryExpr> ::= NUM | '-'NUM | '('<Expr>')'                       \|/ HIGH
*/

/* eg. 
1+5*3
<Expr> ::= <AddSubExpr>
       ::= <MulDivExpr> + <MulDivExpr>
       ::= <PrimaryExpr> + <PrimaryExpr> * <PrimaryExpr>
       ::= NUM:1 + NUM:5 * NUM:3
*/

use std::{io, process::exit};


const DEBUG: bool = true;

fn debug_log(log_info: &str) {
    if DEBUG {
        eprintln!("{}", log_info);
    }
}


fn error_log(log_info: &str) {
    if DEBUG {
        eprintln!("ERROR: {}", log_info);
        exit(-1);
    }
}

#[derive(PartialEq, Copy, Clone)]
enum TokenType {
    NUMBER,
    ADD, SUB, MUL, DIV,
    LEFTPAREN, RIGHTPAREN,
    END
}

struct CalculatorParser {
    src: Vec<u8>,
    number_value: i32,
    current_char_index: usize,
    token: TokenType,
}

impl CalculatorParser {
    fn new(input_str:&str) -> Self {
        let parse = Self {
            src: input_str.as_bytes().to_vec(),
            number_value: 0,
            current_char_index: 0,
            token: TokenType::NUMBER,
        };
        parse
    }

    fn analyze_token(&mut self) {
        while self.current_char_index < self.src.len() && self.src[self.current_char_index].is_ascii_whitespace() {
            self.current_char_index += 1;
        }

        if self.current_char_index >= self.src.len() {
            self.token = TokenType::END;
            debug_log("TOKEN:END");
            return;
        }

        match self.src[self.current_char_index] as char {
            '+' => {
                self.token = TokenType::ADD;
                self.current_char_index += 1;
                debug_log("TOKEN:ADD");
                return;
            }
            '-' => {
                self.token = TokenType::SUB;
                self.current_char_index += 1;
                debug_log("TOKEN:SUB");
                return;
            }
            '*' => {
                self.token = TokenType::MUL;
                self.current_char_index += 1;
                debug_log("TOKEN:MUL");
                return;
            }
            '/' => {
                self.token = TokenType::DIV;
                self.current_char_index += 1;
                debug_log("TOKEN:DIV");
                return;
            }
            '(' => {
                self.token = TokenType::LEFTPAREN;
                self.current_char_index += 1;
                debug_log("TOKEN:LEFTPAREN");
                return;
            }
            ')' => {
                self.token = TokenType::RIGHTPAREN;
                self.current_char_index += 1;
                debug_log("TOKEN:RIGHTPAREN");
                return;
            }
            '0'..='9' => {
                self.number_value = 0;
                while self.current_char_index < self.src.len() {
                    let unchecked_char = self.src[self.current_char_index] as char;
                    if unchecked_char.is_ascii_digit() {
                        self.number_value = self.number_value * 10 + (unchecked_char as i32 - '0' as i32);
                        self.current_char_index += 1;
                    } else {
                        break;
                    }
                }
                self.token = TokenType::NUMBER;
                debug_log("TOKEN::NUMBER");
                return;
            }
            _ => error_log("unknow token"),
        }
    }

    //<Expr> ::= <AddSubExpr>
    fn eval_expr(&mut self) -> i32{
        debug_log("EVAL:Expr");

        self.eval_add_sub_expr()
    }

    //<AddSubExpr> ::= <MulDivExpr> {('+'|'-') <MulDivExpr>}
    fn eval_add_sub_expr(&mut self) -> i32{
        debug_log("EVAL:AddSubExpr");

        let mut add_sub_expr_value = self.eval_mul_div_expr();

        while self.token == TokenType::ADD || self.token == TokenType::SUB {
            let op_token: TokenType = self.token;
            self.analyze_token();
            let temp_value = self.eval_mul_div_expr();

            match op_token {
                TokenType::ADD => add_sub_expr_value += temp_value,
                TokenType::SUB => add_sub_expr_value -= temp_value,
                _ => error_log("Illegal add sub expr"),
            }
        }

        add_sub_expr_value
    }

    //<MulDivExpr> ::= <PrimaryExpr> {('*'|'/') <PrimaryExpr>}
    fn eval_mul_div_expr(&mut self) -> i32{
        debug_log("EVAL:MulDivExpr");

        let mut mul_div_expr_value = self.eval_primary_expr();

        while self.token == TokenType::MUL || self.token == TokenType::DIV {
            let op_token: TokenType = self.token;
            self.analyze_token();
            let temp_value = self.eval_primary_expr();
            // if op_token == TokenType::MUL {
            //     mul_div_expr_value *= temp_value;
            // } else if op_token == TokenType::DIV {
            //     mul_div_expr_value /= temp_value;
            // }
            match op_token {
                TokenType::MUL => mul_div_expr_value *= temp_value,
                TokenType::DIV => {
                    if temp_value == 0 {
                        error_log("Division by zero");
                    } else {
                        mul_div_expr_value /= temp_value
                    }
                },
                _ => error_log("Illegal mul div expr"),
            }
        }

        mul_div_expr_value
    }
    
    //<PrimaryExpr> ::= NUM | '-'NUM | '('<Expr>')'
    fn eval_primary_expr(&mut self) -> i32 {
        debug_log("EVAL:PrimaryExpr");

        let mut primary_expr_value: i32 = 0;

        match self.token {
            TokenType::NUMBER => {
                primary_expr_value = self.number_value;
            }
            TokenType::SUB => {
                self.analyze_token();
                match self.token {
                    TokenType::NUMBER => {
                        primary_expr_value = -self.number_value;
                    }
                    _ => {
                        error_log("Negative not a number");
                    }
                }
            }
            TokenType::LEFTPAREN => {
                self.analyze_token();
                primary_expr_value = self.eval_expr();
                if self.token != TokenType::RIGHTPAREN {
                    error_log("Right pare loss");
                }
            }
            _ => {
                error_log("Illegal primary expr");
            }
        }

        self.analyze_token();
        primary_expr_value
    }
}

fn main() {
    println!("Input your expr:");
    let mut input_string = String::new();
    io::stdin().read_line(&mut input_string).expect("Failed to read line");

    println!("Your input expr: {}", input_string);

    let mut parser = CalculatorParser::new(&input_string);
    parser.analyze_token();
    let result = parser.eval_expr();
    println!("Result: {}", result);

}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn test_calculator_parser_in_right_calc() {
        // this project is using int data type, so all expected results are int
        let test_cases = vec![
            ("1+5*3", 16),
            ("-13/5+2*7+8", 20),
            ("(1+3)*(1024-1024)", 0),
            ("18/(-3+9)", 3),
        ];

        for (input, expected) in test_cases {
            let mut parser = CalculatorParser::new(input);
            parser.analyze_token();
            let result = parser.eval_expr();
            assert_eq!(result, expected, "Failed on input: {}", input);
        }
    }
}