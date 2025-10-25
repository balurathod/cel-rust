use cel::parser::Parser;

fn main() {
    let tests = ["\x0a", "\n", ""]; // \x0a and \n are same but test had both
    for t in &tests {
        let res = Parser::new().parse(t);
        match res {
            Ok(expr) => println!("Input {:?} => Ok (expr id {})", t, expr.id),
            Err(e) => println!("Input {:?} => Err: {} errors", t, e.errors.len()),
        }
    }
}
