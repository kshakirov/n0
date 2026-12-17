use crate::body::{
    parse_http_body, BodyParserState, BodyParserStatus, DelimiterContext, NetworkInput,
};
use crate::header::{parse_http_header, CallbackData, ContentType, HeaderParserState};

#[repr(u8)]
pub enum Phase {
    Header = 0,
    Body = 1,
    Finished = 2,
    HeaderFinished = 3,
}

const CONTENT_LENGTH: usize = 2;
const CONTENT_TYPE: usize = 1;
const PHASE: usize = 0;
const CURRENT_VALUE: usize = 2;

pub fn parse_http_req(
    req_bytes: &[u8],
    i_table: &mut [i32],
    parser_state: &mut [i32],
    body_parser_state: &mut BodyParserState,
    body_start: i32,
) -> (Phase, Option<CallbackData>) {
    let mut r: usize = 0;
    let mut callback_data: CallbackData;
    if parser_state[PHASE] == i32::from(Phase::Header as u8) {
        let state;

        (r, state, callback_data) = parse_http_header(req_bytes, i_table);
        println!("{}\n", callback_data.uri_start);
        if state == HeaderParserState::Success {
            callback_data.body_start = (r as i32);
            parser_state[PHASE] = Phase::HeaderFinished as i32;
            return (Phase::HeaderFinished, Some(callback_data));
        } else {
            parser_state[0] = i32::from(Phase::Header as u8);
            return (Phase::Header, None);
        }
    }
    if parser_state[PHASE] == i32::from(Phase::HeaderFinished as u8) {
        //phase here check if content lengti
        if i_table[CONTENT_LENGTH] > 0 {
            parser_state[PHASE] = i32::from(Phase::Body as u8);
            body_parser_state.state = BodyParserStatus::ReadFixedData;
            body_parser_state.networking_input = NetworkInput::ReadingFixedData;
            body_parser_state.current_value = i_table[CURRENT_VALUE] as usize;
            //                body_parser_state.arena = [0u8; 10].as_mut_ptr();
            body_parser_state.arena_ptr = 0;
            //parse_http_body(body_parser_state, req_bytes, body_start as usize);
            // if body_parser_state.state == BodyParserStatus::Success {
            //     parser_state[PHASE] = i32::from(Phase::Finished as u8);
            // }
            // return (Phase::Body, None);
        } else if i_table[CONTENT_TYPE] == i32::from(ContentType::TransferEncoding as u8) {
            parser_state[PHASE] = i32::from(Phase::Body as u8);
            body_parser_state.state = BodyParserStatus::ReadChunkSize;
            body_parser_state.networking_input = NetworkInput::NeedMoreData;
            body_parser_state.current_value = 0;
            // body_parser_state.arena = [0u8; 10].as_mut_ptr();
            body_parser_state.arena_ptr = 0;
            body_parser_state.delimiter_context = DelimiterContext::NoDelimiter;
            //parse_http_body(body_parser_state, req_bytes, body_start as usize);
            // if body_parser_state.state == BodyParserStatus::Success {
            //     parser_state[PHASE] = i32::from(Phase::Finished as u8);
            // }
            // return (Phase::Body, None);
        } else {
            parser_state[PHASE] = i32::from(Phase::Finished as u8);
            return (Phase::Finished, None);
        }
    }

    if parser_state[0] == i32::from(Phase::Body as u8) {
        parse_http_body(body_parser_state, req_bytes, body_start as usize);
        if body_parser_state.state == BodyParserStatus::Success {
            parser_state[PHASE] = i32::from(Phase::Finished as u8);
        }

        return (Phase::Body, None);
    }

    return (Phase::Body, None);
    //hrere will be body state analysys
}
