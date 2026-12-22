pub const CHUNK_SECS: u64 = 30;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Chunk {
    pub index: usize,
    pub start_secs: u64,
    pub end_secs: u64,
}

pub fn plan_chunks(count: usize) -> Vec<Chunk> {
    (0..count)
        .map(|index| {
            let start_secs = index as u64 * CHUNK_SECS;
            Chunk {
                index,
                start_secs,
                end_secs: start_secs + CHUNK_SECS,
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plans_contiguous_thirty_second_chunks() {
        let chunks = plan_chunks(3);
        assert_eq!(chunks.len(), 3);
        assert_eq!((chunks[0].start_secs, chunks[0].end_secs), (0, 30));
        assert_eq!((chunks[1].start_secs, chunks[1].end_secs), (30, 60));
        assert_eq!((chunks[2].start_secs, chunks[2].end_secs), (60, 90));
        assert_eq!(chunks[2].index, 2);
    }

    #[test]
    fn plans_nothing_for_zero_chunks() {
        assert!(plan_chunks(0).is_empty());
    }
}
