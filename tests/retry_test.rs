use agent_2pc::retry::RetryPolicy;

#[test]
fn retry_policy_respects_max_attempts() {
    let policy = RetryPolicy {
        max_attempts: 3,
        base_delay_ms: 50,
        max_delay_ms: 500,
    };
    assert!(policy.should_retry(0));
    assert!(policy.should_retry(2));
    assert!(!policy.should_retry(3));
}

#[test]
fn retry_delay_doubles_and_clamps() {
    let policy = RetryPolicy {
        max_attempts: 6,
        base_delay_ms: 100,
        max_delay_ms: 500,
    };
    assert_eq!(policy.compute_delay_ms(0), 100);
    assert_eq!(policy.compute_delay_ms(1), 200);
    assert_eq!(policy.compute_delay_ms(2), 400);
    assert_eq!(policy.compute_delay_ms(3), 500);
    assert_eq!(policy.compute_delay_ms(10), 500);
}
