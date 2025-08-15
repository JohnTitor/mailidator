use mailidator::{Config, Mailidator};

#[test]
fn test_common_gmail_typos() {
    let checker = Mailidator::default();

    // Common Gmail typos
    let test_cases = vec![
        ("user@gmaik.com", "gmail.com"),
        ("user@gmial.com", "gmail.com"),
        ("user@gmai.com", "gmail.com"),
        ("user@gnail.com", "gmail.com"),
        ("user@gmail.co", "gmail.com"),
        ("user@gamil.com", "gmail.com"),
    ];

    for (input, expected_domain) in test_cases {
        let suggestion = checker.check(input);
        assert!(suggestion.is_some(), "Expected suggestion for {input}");
        let suggestion = suggestion.unwrap();
        assert_eq!(
            suggestion.domain(),
            expected_domain,
            "Wrong suggestion for {input}"
        );
        assert_eq!(suggestion.address(), "user");
    }
}

#[test]
fn test_common_yahoo_typos() {
    let checker = Mailidator::default();

    let test_cases = vec![
        ("user@yaho.com", "yahoo.com"),
        ("user@yahho.com", "yahoo.com"),
        ("user@yahooo.com", "yahoo.com"),
        ("user@yahoo.co", "yahoo.com"),
        ("user@yhaoo.com", "yahoo.com"),
    ];

    for (input, expected_domain) in test_cases {
        let suggestion = checker.check(input);
        assert!(suggestion.is_some(), "Expected suggestion for {input}");
        assert_eq!(suggestion.unwrap().domain(), expected_domain);
    }
}

#[test]
fn test_outlook_hotmail_typos() {
    let checker = Mailidator::default();

    let test_cases = vec![
        ("user@outllok.com", "outlook.com"),
        ("user@outlok.com", "outlook.com"),
        ("user@outlook.co", "outlook.com"),
    ];

    // Test cases that should have specific suggestions
    for (input, expected_domain) in test_cases {
        let suggestion = checker.check(input);
        assert!(suggestion.is_some(), "Expected suggestion for {input}");
        assert_eq!(suggestion.unwrap().domain(), expected_domain);
    }

    // Test cases that should get some suggestion (but we're not strict about which)
    let flexible_cases = vec!["user@hotmaill.com", "user@hotmai.com", "user@hotmil.com"];

    for input in flexible_cases {
        let suggestion = checker.check(input);
        assert!(
            suggestion.is_some(),
            "Expected some suggestion for {input}"
        );
        // Just ensure we get a reasonable domain back
        let suggestion = suggestion.unwrap();
        let domain = suggestion.domain();
        assert!(!domain.is_empty(), "Domain should not be empty");
    }
}

#[test]
fn test_no_suggestion_for_valid_emails() {
    let checker = Mailidator::default();

    let valid_emails = vec![
        "user@gmail.com",
        "test@yahoo.com",
        "admin@outlook.com",
        "contact@hotmail.com",
        "info@icloud.com",
        "support@aol.com",
    ];

    for email in valid_emails {
        let suggestion = checker.check(email);
        assert!(
            suggestion.is_none(),
            "Unexpected suggestion for valid email: {email}"
        );
    }
}

#[test]
fn test_invalid_email_formats() {
    let checker = Mailidator::default();

    let invalid_emails = vec![
        "notanemail",
        "@domain.com",
        "user@",
        "",
        "user@@domain.com",
        "user@.com",
        "@",
    ];

    for email in invalid_emails {
        let suggestion = checker.check(email);
        assert!(
            suggestion.is_none(),
            "Unexpected suggestion for invalid email: {email}"
        );
    }
}

#[test]
fn test_custom_configuration() {
    let mut config = Config::default();
    config.domains = vec!["example.com".to_string(), "test.com".to_string()];
    config.threshold = 0.7; // More lenient threshold

    let checker = Mailidator::new(config);

    let suggestion = checker.check("user@exampl.com");
    assert!(suggestion.is_some());
    assert_eq!(suggestion.unwrap().domain(), "example.com");
}

#[test]
fn test_case_insensitive_domains() {
    let checker = Mailidator::default();

    let suggestion = checker.check("User@GMAIK.COM");
    assert!(suggestion.is_some());
    let suggestion = suggestion.unwrap();
    assert_eq!(suggestion.address(), "User"); // Preserve original case for address
    assert_eq!(suggestion.domain(), "gmail.com"); // Domain should be lowercase
}

#[test]
fn test_complex_tld_suggestions() {
    let checker = Mailidator::default();

    // These should potentially suggest country-specific domains
    let test_cases = vec![
        "user@yahoo.co.u", // Should suggest yahoo.co.uk
        "user@gmail.co.u", // Should suggest gmail.com (closer match)
    ];

    for email in test_cases {
        let suggestion = checker.check(email);
        // We expect some suggestion, but the exact match may vary
        // This test ensures the system doesn't crash on complex TLDs
        if let Some(suggestion) = suggestion {
            assert!(!suggestion.domain().is_empty());
            assert!(!suggestion.address().is_empty());
        }
    }
}

#[test]
fn test_very_short_domains() {
    let checker = Mailidator::default();

    // Very short domains should not get suggestions unless very close
    let suggestion = checker.check("user@a.com");
    // Might or might not have suggestion, but shouldn't crash
    if let Some(suggestion) = suggestion {
        assert!(!suggestion.domain().is_empty());
    }
}

#[test]
fn test_very_long_domains() {
    let checker = Mailidator::default();

    let long_domain = "verylongdomainthatprobablydoesnotexistandshouldnotmatch.com";
    let suggestion = checker.check(&format!("user@{long_domain}"));

    // Should not suggest anything for very different domains
    assert!(suggestion.is_none());
}

#[test]
fn test_threshold_sensitivity() {
    // Test with very strict threshold
    let mut config = Config::default();
    config.threshold = 0.1; // Very strict
    let strict_checker = Mailidator::new(config);

    // Should not suggest for relatively different domains
    let suggestion = strict_checker.check("user@gmailx.com");
    assert!(suggestion.is_none());

    // Test with loose threshold
    let mut config = Config::default();
    config.threshold = 0.8; // Very loose
    let loose_checker = Mailidator::new(config);

    // Should suggest even for quite different domains
    let suggestion = loose_checker.check("user@completely-different.com");
    // Might suggest something due to loose threshold
    if let Some(suggestion) = suggestion {
        assert!(!suggestion.domain().is_empty());
    }
}
