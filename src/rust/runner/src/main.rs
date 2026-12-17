use n0_core::{
    brzozowski_decoder, brzozowski_router, parse_http_body, parse_http_header, parse_http_req,
    post_bitwise_machine, routes_to_active_word, BodyParserState, BodyParserStatus, ContentType,
    DelimiterContext, HeaderParserState, Method, NetworkInput,
};

fn main() {
    test_fixed_body();
    test_chunked_body();
    test_unknown_transfer_encoding();
    test_router_and_pbm();
    test_post_bitwise_machine();
}

fn test_fixed_body() {
    let request = "POST /users/123 HTTP/1.1\r\nHost: localhost:8080\r\nUser-Agent: SclerotixTest\r\nAccept: */*\r\ncontent-length: 10\r\n\r\n0123456789";
    let mut buf: Vec<u8> = request.as_bytes().to_vec();
    let mut header_state: Vec<i32> = [0, 1, 0, 4].to_vec();
    let mut parser_state: Vec<i32> = [0, 0, 0, 0, 0].to_vec();
    let (body_start, state, callback_data) = parse_http_header(&mut buf, &mut header_state);

    assert!(state == HeaderParserState::Success);
    assert_eq!(header_state[0], Method::POST as i32);
    assert_eq!(header_state[1], ContentType::ContentLength as i32);
    assert_eq!(header_state[2], 10);
    assert_eq!(buf[body_start], b'0');
    assert_eq!(callback_data.uri_start, 5);

    let mut arena = vec![0u8; 10];
    let mut body_state = BodyParserState {
        state: BodyParserStatus::ReadFixedData,
        networking_input: NetworkInput::ReadingFixedData,
        current_value: header_state[2] as usize,
        arena: &mut arena,
        arena_ptr: 0,
        delimiter_context: DelimiterContext::NoDelimiter,
    };
    parse_http_body(&mut body_state, &buf, body_start);
    parse_http_req(&buf, &mut header_state, &mut parser_state, &mut body_state, 0);

    // Один запрос в трёх порциях, состояние общее, арена каждый раз новая.
    let parts: [&[u8]; 3] = [
        b"POST /users/123 HTTP/1.1\r\ncontent-length: 10\r\n\r\n0123",
        b"456",
        b"789",
    ];
    let mut header_state = [0i32; 4];
    let mut parser_state = [0i32; 5];
    let mut body_state = BodyParserState {
        state: BodyParserStatus::ReadFixedData,
        networking_input: NetworkInput::ReadingFixedData,
        current_value: header_state[2] as usize,
        arena: &mut arena,
        arena_ptr: 0,
        delimiter_context: DelimiterContext::NoDelimiter,
    };
    let (phase, callback_data) = parse_http_req(
        parts[0],
        &mut header_state,
        &mut parser_state,
        &mut body_state,
        0,
    );
    assert_eq!(phase as i32, 3); // HeaderFinished
    let body_start = callback_data.expect("completed headers must return offsets").body_start;
    parse_http_req(
        parts[0],
        &mut header_state,
        &mut parser_state,
        &mut body_state,
        body_start,
    );
    assert_eq!(&body_state.arena[..body_state.arena_ptr], b"0123");

    let mut second_arena = [0u8; 3];
    body_state.arena = &mut second_arena;
    parse_http_req(
        parts[1],
        &mut header_state,
        &mut parser_state,
        &mut body_state,
        0,
    );
    assert_eq!(&body_state.arena[..body_state.arena_ptr], b"456");

    let mut third_arena = [0u8; 3];
    body_state.arena = &mut third_arena;
    parse_http_req(
        parts[2],
        &mut header_state,
        &mut parser_state,
        &mut body_state,
        0,
    );
    assert_eq!(parser_state[0], 2);
    assert_eq!(&body_state.arena[..body_state.arena_ptr], b"789");
}

fn test_chunked_body() {
    // Один чанк с телом abc и завершающий нулевой чанк.
    let chunk = b"3\r\nabc\r\n0\r\n\r\n";
    let request = b"POST /users/123 HTTP/1.1\r\nHost: localhost:9092\r\ntransfer-encoding: chunked\r\n\r\n3\r\nabc\r\n2\r\nde\r\n0\r\n\r\n";
    let mut header_state = [0i32; 4];
    let (_, header_status, callback_data) = parse_http_header(request, &mut header_state);
    assert!(header_status == HeaderParserState::Success);
    assert_eq!(header_state[0], Method::POST as i32);
    assert_eq!(header_state[1], ContentType::TransferEncoding as i32);
    assert_eq!(header_state[2], 0);
    assert_eq!(callback_data.uri_start, 5);
    let mut arena = [0u8; 3];
    let mut state = BodyParserState {
        state: BodyParserStatus::ReadChunkSize,
        networking_input: NetworkInput::NeedMoreData,
        current_value: 0,
        arena: &mut arena,
        arena_ptr: 0,
        delimiter_context: DelimiterContext::NoDelimiter,
    };
    parse_http_body(&mut state, chunk, 0);
    assert_eq!(state.state, BodyParserStatus::Success);
    assert_eq!(&state.arena[..state.arena_ptr], b"abc");

    // Два HTTP-чанка в одном входном буфере.
    let chunks = b"3\r\nabc\r\n2\r\nde\r\n0\r\n\r\n";
    let mut arena = [0u8; 5];
    let mut state = BodyParserState {
        state: BodyParserStatus::ReadChunkSize,
        networking_input: NetworkInput::NeedMoreData,
        current_value: 0,
        arena: &mut arena,
        arena_ptr: 0,
        delimiter_context: DelimiterContext::NoDelimiter,
    };
    parse_http_body(&mut state, chunks, 0);
    assert_eq!(state.state, BodyParserStatus::Success);
    assert_eq!(&state.arena[..state.arena_ptr], b"abcde");

    // Тот же вход по сетевым порциям. Каждая получает свежую арену.
    let mut first_arena = [0u8; 3];
    let mut state = BodyParserState {
        state: BodyParserStatus::ReadChunkSize,
        networking_input: NetworkInput::NeedMoreData,
        current_value: 0,
        arena: &mut first_arena,
        arena_ptr: 0,
        delimiter_context: DelimiterContext::NoDelimiter,
    };
    parse_http_body(&mut state, b"3\r", 0);
    assert_eq!(state.state, BodyParserStatus::ExpectChunkLf);
    assert_eq!(state.arena_ptr, 0);

    let mut second_arena = [0u8; 3];
    state.arena = &mut second_arena;
    parse_http_body(&mut state, b"\nab", 0);
    assert_eq!(&state.arena[..state.arena_ptr], b"ab");
    assert_eq!(state.current_value, 1);

    let mut third_arena = [0u8; 3];
    state.arena = &mut third_arena;
    parse_http_body(&mut state, b"c\r\n2\r\nd", 0);
    assert_eq!(&state.arena[..state.arena_ptr], b"cd");
    assert_eq!(state.current_value, 1);

    let mut fourth_arena = [0u8; 3];
    state.arena = &mut fourth_arena;
    parse_http_body(&mut state, b"e\r\n0\r\n\r", 0);
    assert_eq!(&state.arena[..state.arena_ptr], b"e");
    assert_eq!(state.state, BodyParserStatus::ExpectFinalLf);

    let mut fifth_arena = [0u8; 1];
    state.arena = &mut fifth_arena;
    parse_http_body(&mut state, b"\n", 0);
    assert_eq!(state.arena_ptr, 0);
    assert_eq!(state.state, BodyParserStatus::Success);
}

fn test_unknown_transfer_encoding() {
    let mut header_state = [0i32; 4];
    let request = b"POST /users/123 HTTP/1.1\r\nHost: localhost:9092\r\ntransfer-encoding: chunsked\r\n\r\n3\r\nabc\r\n2\r\nde\r\n0\r\n\r\n";
    let (_, state, callback_data) = parse_http_header(request, &mut header_state);

    assert!(state == HeaderParserState::Success);
    assert_eq!(header_state[0], Method::POST as i32);
    assert_eq!(header_state[1], ContentType::NoContent as i32);
    assert_eq!(header_state[2], 0);
    assert_eq!(callback_data.uri_start, 5);
}

fn test_router_and_pbm() {
    let routes: Vec<Vec<u8>> = vec![
        b"/users/home/delete".to_vec(),
        b"/mail/user/{id}".to_vec(),
        b"/book/author/{ids}".to_vec(),
        b"/home/box/{id}/sent".to_vec(),
        b"/home/box/uknown/sent".to_vec(),
    ];
    let p_len_1 = routes[1].len();
    let p_len_2 = routes[2].len();
    let (compiled_routes, tape) = brzozowski_router(routes);

    assert_eq!(tape.len(), 128);
    assert_eq!(tape[1], 130);
    assert_eq!(tape[2], 130);
    assert_eq!(tape[3], 132);
    assert_eq!(compiled_routes.len(), 5);
    for (route_id, compiled) in compiled_routes.iter().enumerate() {
        assert_eq!(compiled[3] as usize, route_id);
        assert_eq!(compiled[4], b'/');
    }

    assert_eq!(compiled_routes[1].len(), p_len_1 + 128 + 3);
    assert_eq!(compiled_routes[2].len(), p_len_2 + 128 - 1 + 4);
    assert_eq!(compiled_routes[2][1], (p_len_2 + 128 - 1) as u8);
    assert_eq!(compiled_routes[1][p_len_1 + 128], 2);
    assert_eq!(compiled_routes[2][p_len_2 + 128 - 1], 3);

    let result = brzozowski_decoder(compiled_routes.clone(), b"/home/box/123/sent".to_vec());
    assert_eq!(result.len(), 1);
    assert_eq!(result[0][1], 22);
    assert_eq!(result[0][3], 3);

    let result = brzozowski_decoder(compiled_routes, b"/home/box/uknown/sent".to_vec());
    assert_eq!(result.len(), 2);
    assert_eq!(result[0][1], 25);
    assert_eq!(result[0][3], 3);
    assert_eq!(result[1][3], 4);

    // PBM получает исходные RouteID даже после удаления кандидатов.
    let route_hits = routes_to_active_word(&result);
    assert_eq!(route_hits, 24); // RouteIDs 3 and 4
    let route_facts: [u8; 128] = tape.try_into().expect("PBM requires 128 facts");
    let (valid_mask, weight_masks) = n0_core::build_pbm_masks(&route_facts);
    let winners = post_bitwise_machine(route_hits, valid_mask, weight_masks);
    assert_eq!(winners, 16); // RouteID 4: static route, weight zero
}

fn test_post_bitwise_machine() {
    let mut facts = [0u8; 128];
    let active: u128 = 7 + 16;
    facts[0] = 128 + 4;
    facts[1] = 128 + 8;
    facts[2] = 64;
    facts[4] = 32;

    let (valid_mask, weight_masks) = n0_core::build_pbm_masks(&facts);
    let result = post_bitwise_machine(active, valid_mask, weight_masks);
    assert_eq!(result, 1);
}
