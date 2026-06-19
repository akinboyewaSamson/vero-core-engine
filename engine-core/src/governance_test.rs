#[cfg(test)]
mod test {
    use super::*;
    use crate::types::VoteConfiguration;

    #[test]
    fn test_exact_quorum_boundary() {
        let config = VoteConfiguration {
            total_voting_power: 300_000,
            quorum_threshold_bps: 6667, 
        };
        // Exactly matches threshold boundary parameters (300,000 * 6667 / 10000 = 200,010)
        assert!(check_strict_quorum(200_010, config.clone()));
        // Fails boundary verification cleanly by a single unit step
        assert!(!check_strict_quorum(200_009, config));
    }
}
