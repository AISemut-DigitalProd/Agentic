use std::net::{IpAddr, Ipv4Addr, Ipv6Addr};

const GLOBAL_UNICAST_START: u16 = 0x2000;
const GLOBAL_UNICAST_END: u16 = 0x3fff;
const IETF_PROTOCOL_BLOCK: u16 = 0x2001;
const IETF_PROTOCOL_MAX: u16 = 0x01ff;
const DOCUMENTATION_PREFIX: u16 = 0x0db8;
const SIX_TO_FOUR: u16 = 0x2002;
const DOCUMENTATION_V6: u16 = 0x3fff;

pub fn public_ip(ip: IpAddr) -> bool {
    match ip {
        IpAddr::V4(ip) => public_v4(ip),
        IpAddr::V6(ip) => public_v6(ip),
    }
}

fn public_v4(ip: Ipv4Addr) -> bool {
    let [a, b, c, _] = ip.octets();
    let reserved_first = matches!(a, 0 | 10 | 127 | 224..=255);
    let reserved_pair = matches!(
        (a, b),
        (100, 64..=127) | (169, 254) | (172, 16..=31) | (192, 168) | (198, 18..=19)
    );
    let reserved_triple = matches!(
        (a, b, c),
        (192, 0, 0) | (192, 0, 2) | (192, 88, 99) | (198, 51, 100) | (203, 0, 113)
    );
    !(reserved_first || reserved_pair || reserved_triple)
}

fn public_v6(ip: Ipv6Addr) -> bool {
    if let Some(v4) = ip.to_ipv4_mapped() {
        return public_v4(v4);
    }
    let [a, b, ..] = ip.segments();
    let global = (GLOBAL_UNICAST_START..=GLOBAL_UNICAST_END).contains(&a);
    let special = (a == IETF_PROTOCOL_BLOCK
        && (b <= IETF_PROTOCOL_MAX || b == DOCUMENTATION_PREFIX))
        || a == SIX_TO_FOUR
        || a == DOCUMENTATION_V6;
    global && !special
}
