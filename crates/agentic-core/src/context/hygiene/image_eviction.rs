pub const OUTBOUND_IMAGE_LIMIT: usize = 20;
pub const OUTBOUND_IMAGE_BUDGET_BYTES: usize = 24_000_000;
pub const IMAGE_EVICTION_BATCH: usize = 8;
pub const OUTBOUND_IMAGE_FLOOR: usize = 3;

pub struct ImageCarrier {
    pub blocks: usize,
    pub bytes: usize,
}

pub fn retire_count(carriers_newest_first: &[ImageCarrier]) -> usize {
    let total = carriers_newest_first.len();
    let kept_totals = cumulative_totals(carriers_newest_first);
    let fits = |kept: usize| {
        let (blocks, bytes) = kept_totals[kept];
        blocks <= OUTBOUND_IMAGE_LIMIT && bytes <= OUTBOUND_IMAGE_BUDGET_BYTES
    };
    if fits(total) {
        return 0;
    }
    let floor = OUTBOUND_IMAGE_FLOOR.min(total);
    let max_retire = total - floor;
    if max_retire == 0 {
        return 0;
    }
    let window = (0..=total).rev().find(|&kept| fits(kept)).unwrap_or(0);
    let quantum = IMAGE_EVICTION_BATCH
        .min(window.saturating_sub(floor))
        .max(1);
    let mut retire = 0;
    while retire < max_retire {
        retire = (retire + quantum).min(max_retire);
        if fits(total - retire) {
            break;
        }
    }
    retire
}

fn cumulative_totals(carriers: &[ImageCarrier]) -> Vec<(usize, usize)> {
    let mut totals = Vec::with_capacity(carriers.len() + 1);
    let mut running = (0, 0);
    totals.push(running);
    for carrier in carriers {
        running = (running.0 + carrier.blocks, running.1 + carrier.bytes);
        totals.push(running);
    }
    totals
}
