#[cfg(test)]
mod test {
    use super::*;
    use crate::types::VoteConfiguration;

    #[test]
    fn test_exact_quorum_boundary() {
        let config = VoteConfiguration {
            total_voting_power: 300_000,
            quorum_threshold_bps: 6667, // Requires exactly 66.67%
        };
        
        // Exactly meeting threshold condition (300,000 * 6667 / 10000 = 200,010)
        assert!(check_strict_quorum(200_010, config.clone()));
        
        // Fails by an individual unit weight step
        assert!(!check_strict_quorum(200_009, config));
    }

    #[test]
    fn test_zero_total_power_fails() {
        let config = VoteConfiguration {
            total_voting_power: 0,
            quorum_threshold_bps: 5000,
        };
        assert!(!check_strict_quorum(100, config));
    }
}
