pub fn brzozowski_router(routes: Vec<Vec<u8>>) -> (Vec<Vec<u8>>, Vec<u8>) {
    let mut new_urls: Vec<Vec<u8>> = vec![];
    let mut tape: Vec<u8> = vec![0u8; 128];
    let mut tape_cursor: usize = 0;
    for r in routes {
        let mut param_begin = 0;
        let mut param_end;
        let mut is_parameter = false;
        //let suffix: Vec<u8> = vec![0u8; 1024];
        let mut params: Vec<Vec<u8>> = vec![];
        //let buffer_size = 128;
        let mut new_url = vec![];
        new_url.push(0);
        new_url.push(0); //this will index of params bytes
        new_url.push(0); //number of parameters
        new_url.push(tape_cursor as u8); //original RouteID, also the fact tape index
        let mut reversed_weights_vector: Vec<u8> = vec![];
        let mut current_segment: usize = 0;
        for (i, s) in r.iter().enumerate() {
            match *s {
                47 => {
                    reversed_weights_vector.push(0);
                    current_segment += 1;
                    new_url.push(*s);
                }
                123 => {
                    param_begin = i;
                    is_parameter = true;
                }
                125 => {
                    param_end = i;
                    //assuming that { starts after / and after } goes /
                    print!("{}", *s as char);
                    if param_end > 0 && param_begin > 0 {
                        //computing how many 128 bytes of { must be inserted
                        params.push(r[param_begin + 1..param_end].to_vec());
                    }
                    for _i in 0..128 {
                        new_url.push(123);
                    }
                    if param_begin > 0 {
                        println!(
                            ", param begins at {}, param ends at {}",
                            param_begin, param_end
                        );
                    }
                    is_parameter = false;
                    reversed_weights_vector[current_segment - 1] = 1;
                }
                _ => {
                    if !is_parameter {
                        new_url.push(*s);
                    }
                }
            }
        }
        let l_n = new_url.len();
        new_url[0] = (l_n >> 8) as u8;
        new_url[1] = l_n as u8;
        new_url[2] = params.len() as u8;
        if params.len() > 0 {
            for p in params {
                if p.len() > 0 {
                    new_url.push(p.len() as u8);
                    for p_elem in p {
                        new_url.push(p_elem);
                    }
                }
            }
        }

        new_urls.push(new_url);
        reversed_weights_vector.reverse();
        tape[tape_cursor] = reversed_weights_vector
            .iter()
            .enumerate()
            .fold(0, |acc, (index, &x)| acc + (&x << (index + 1)))
            + 128;
        tape_cursor += 1;
    }
    (new_urls, tape)
}

pub fn brzozowski_decoder(mut compiled_routes: Vec<Vec<u8>>, route: Vec<u8>) -> Vec<Vec<u8>> {
    for (z, b) in route.iter().enumerate() {
        let i = z + 4;
        let mut to_delete: Vec<i8> = vec![];
        let mut end = compiled_routes.len();
        for y in 0..end {
            if compiled_routes[y][i] != *b {
                if compiled_routes[y][i] != 123 {
                    to_delete.push(y as i8);
                } else if *b == 47 {
                    let next_slash =
                        memchr::memchr(b'/', &compiled_routes[y][i..]).map(|offset| i + offset);
                    match next_slash {
                        Some(pos) => {
                            compiled_routes[y].drain(i..pos);
                            let mut current_len: u16 = compiled_routes[y][0] as u16;
                            current_len = current_len << 8;
                            current_len += compiled_routes[y][1] as u16;
                            current_len -= (pos - i) as u16;
                            compiled_routes[y][0] = (current_len >> 8) as u8;
                            compiled_routes[y][1] = current_len as u8;
                        }
                        None => {
                            if route.len() > z + 1 {
                                to_delete.push(y as i8);
                            }
                        }
                    }
                } else {
                    compiled_routes[y][i] = *b;
                }
            }
        }
        to_delete.sort_by(|a, b| b.cmp(a));
        for d in to_delete {
            if compiled_routes.len() > 0 {
                compiled_routes.remove(d as usize);
            } else {
            }
        }
        end = compiled_routes.len();
    }
    return compiled_routes;
}

/// Builds the PBM input word from surviving routes using their original RouteIDs.
pub fn routes_to_active_word(routes: &[Vec<u8>]) -> u128 {
    let mut active = 0u128;
    for route in routes {
        let route_id = route[3];
        assert!(route_id < 128, "RouteID must fit the PBM index word");
        active |= 1u128 << route_id;
    }
    active
}

pub fn post_bitwise_machine(indices: u128, facts: [u8; 128]) -> u128 {
    let mut a: u128 = 0;
    let mut mask: u128 = 0;
    for (i, _fact) in facts.iter().enumerate() {
        let valid = u128::from((facts[i] & 0x80) == 128);
        mask |= u128::from(valid) << i;
        //        println!("result {} mask = {} \n", a, mask);
    }
    a |= indices & mask;
    print!("before weights a is {}\n", a);
    let b_mask: u8 = 64;
    for m in 0..6 {
        let b_i_mask = b_mask >> m;
        let mut b: u128 = 0;

        for (i, fact) in facts.iter().enumerate() {
            let b_i = u128::from(fact & b_i_mask == b_i_mask);
            b |= u128::from(b_i << i);
        }
        b = b & a;
        if a ^ b != 0 {
            a = a ^ b;
        }
        println!("a is {} b is {}\n", a, b);
    }

    return a;
}
