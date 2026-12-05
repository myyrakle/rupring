use crate::{self as rupring, header, http::meme};

#[rupring_macro::GetMapping(path = /)]
pub fn get_docs(_: rupring::Request) -> rupring::Response {
    rupring::Response::new()
        .text(super::html::DOCS_INDEX_HTML)
        .header(header::CONTENT_TYPE, meme::HTML)
}

#[rupring_macro::GetMapping(path = /scalar-api-reference.js)]
pub fn get_scalar_bundle(_: rupring::Request) -> rupring::Response {
    // Browser standalone bundle from the npm package @scalar/api-reference.
    let bundle = include_str!("scalar-api-reference-1.88.2.js");

    rupring::Response::new()
        .text(bundle)
        .header(header::CONTENT_TYPE, "text/javascript; charset=utf-8")
}
