const ENTITLEMENT_MARKERS: [&str; 6] = [
    "not entitled",
    "entitlement",
    "does not have access",
    "access denied",
    "permission denied",
    "forbidden",
];

pub fn is_entitlement_rejection(message: &str) -> bool {
    let lowered = message.to_lowercase();
    ENTITLEMENT_MARKERS
        .iter()
        .any(|marker| lowered.contains(marker))
}
