// Compile-verified copy of the CONTRACT.md example.
fn main() {
    use token_stream::{Span, Token, TokenKind, TokenStream};
    let toks = vec![
        Token::new(TokenKind::Ident, "x", Span::initial()),
        Token::eof(Span::initial()),
    ];
    let mut stream = TokenStream::new(toks);
    assert!(stream.check(TokenKind::Ident));
    assert_eq!(stream.consume().text, "x");
    assert!(stream.is_eof());
}
