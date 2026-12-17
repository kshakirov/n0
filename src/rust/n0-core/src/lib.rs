mod body;
mod header;
mod request;
mod router;
pub use body::{
    parse_http_body, BodyParserState, BodyParserStatus, DelimiterContext, NetworkInput,
};
pub use header::{parse_http_header, ContentType, HeaderParserState, Method};
pub use request::{parse_http_req, Phase};

pub use router::{
    brzozowski_decoder, brzozowski_router, build_pbm_masks, post_bitwise_machine,
    routes_to_active_word,
};
pub fn add(left: u64, right: u64) -> u64 {
    left + right
}
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_works() {
        let result = add(2, 2);
        assert_eq!(result, 4);
    }
}
