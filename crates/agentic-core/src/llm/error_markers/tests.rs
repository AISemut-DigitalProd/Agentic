use super::*;
use crate::llm::classify_error;

struct Case {
    provider: &'static str,
    status: u16,
    body: &'static str,
    expected: ErrorKind,
}

const CASES: [Case; 20] = [
    Case {
        provider: "openrouter free daily",
        status: 429,
        body: r#"{"error":{"message":"Rate limit exceeded: free-models-per-day. Add 10 credits to unlock 1000 free model requests per day","code":429}}"#,
        expected: ErrorKind::DailyQuota,
    },
    Case {
        provider: "openrouter credits",
        status: 402,
        body: r#"{"error":{"message":"Insufficient credits. Add more using https://openrouter.ai/settings/credits","code":402}}"#,
        expected: ErrorKind::Billing,
    },
    Case {
        provider: "openrouter plain rate limit",
        status: 429,
        body: r#"{"error":{"message":"Provider returned error","code":429,"metadata":{"raw":"temporarily rate-limited upstream"}}}"#,
        expected: ErrorKind::Transient,
    },
    Case {
        provider: "openai quota",
        status: 429,
        body: r#"{"error":{"message":"You exceeded your current quota, please check your plan and billing details.","type":"insufficient_quota","code":"insufficient_quota"}}"#,
        expected: ErrorKind::Billing,
    },
    Case {
        provider: "openai content policy",
        status: 400,
        body: r#"{"error":{"message":"Your request was rejected as a result of our safety system.","type":"invalid_request_error","code":"content_policy_violation"}}"#,
        expected: ErrorKind::ContentPolicy,
    },
    Case {
        provider: "openai model missing",
        status: 404,
        body: r#"{"error":{"message":"The model `gpt-9` does not exist or you do not have access to it.","type":"invalid_request_error","code":"model_not_found"}}"#,
        expected: ErrorKind::ModelNotFound,
    },
    Case {
        provider: "openai context",
        status: 400,
        body: r#"{"error":{"message":"This model's maximum context length is 128000 tokens. However, your messages resulted in 150000 tokens.","code":"context_length_exceeded"}}"#,
        expected: ErrorKind::ContextLimit,
    },
    Case {
        provider: "anthropic credits",
        status: 400,
        body: r#"{"type":"error","error":{"type":"invalid_request_error","message":"Your credit balance is too low to access the Anthropic API. Please go to Plans & Billing to upgrade or purchase credits."}}"#,
        expected: ErrorKind::Billing,
    },
    Case {
        provider: "anthropic thinking signature",
        status: 400,
        body: r#"{"type":"error","error":{"type":"invalid_request_error","message":"messages.1.content.0: Invalid `signature` in `thinking` block"}}"#,
        expected: ErrorKind::ThinkingSignature,
    },
    Case {
        provider: "anthropic payload",
        status: 413,
        body: r#"{"type":"error","error":{"type":"request_too_large","message":"Request exceeds the maximum allowed number of bytes."}}"#,
        expected: ErrorKind::PayloadTooLarge,
    },
    Case {
        provider: "anthropic model missing",
        status: 404,
        body: r#"{"type":"error","error":{"type":"not_found_error","message":"model: claude-nope-9"}}"#,
        expected: ErrorKind::ModelNotFound,
    },
    Case {
        provider: "anthropic overloaded",
        status: 529,
        body: r#"{"type":"error","error":{"type":"overloaded_error","message":"Overloaded"}}"#,
        expected: ErrorKind::Transient,
    },
    Case {
        provider: "zai balance",
        status: 429,
        body: r#"{"error":{"code":"1113","message":"Insufficient balance or no resource package. Please recharge."}}"#,
        expected: ErrorKind::Billing,
    },
    Case {
        provider: "zai unknown model",
        status: 400,
        body: r#"{"error":{"code":"1211","message":"Unknown Model, please check the model code."}}"#,
        expected: ErrorKind::ModelNotFound,
    },
    Case {
        provider: "zai sensitive content",
        status: 400,
        body: r#"{"error":{"code":"1301","message":"The system detected that the input or generated content may contain sensitive content."}}"#,
        expected: ErrorKind::ContentPolicy,
    },
    Case {
        provider: "gemini daily quota",
        status: 429,
        body: r#"{"error":{"code":429,"message":"Quota exceeded for metric: generativelanguage.googleapis.com/generate_content_free_tier_requests, quota_id: GenerateRequestsPerDayPerProjectPerModel-FreeTier","status":"RESOURCE_EXHAUSTED"}}"#,
        expected: ErrorKind::DailyQuota,
    },
    Case {
        provider: "gemini model missing",
        status: 404,
        body: r#"{"error":{"code":404,"message":"models/gemini-9-pro is not found for API version v1beta, or is not supported for generateContent.","status":"NOT_FOUND"}}"#,
        expected: ErrorKind::ModelNotFound,
    },
    Case {
        provider: "gemini blocked prompt",
        status: 400,
        body: r#"{"promptFeedback":{"blockReason":"PROHIBITED_CONTENT"}}"#,
        expected: ErrorKind::ContentPolicy,
    },
    Case {
        provider: "gemini bad key",
        status: 400,
        body: r#"{"error":{"code":400,"message":"API key not valid. Please pass a valid API key.","status":"INVALID_ARGUMENT"}}"#,
        expected: ErrorKind::BadRequest,
    },
    Case {
        provider: "openai invalid key",
        status: 401,
        body: r#"{"error":{"message":"Incorrect API key provided: sk-abc.","type":"invalid_request_error","code":"invalid_api_key"}}"#,
        expected: ErrorKind::PermanentModel,
    },
];

#[test]
fn real_provider_bodies_classify_to_their_kind() {
    for case in &CASES {
        assert_eq!(
            classify_error(case.status, case.body),
            case.expected,
            "{}",
            case.provider
        );
    }
}

#[test]
fn quota_helpers_separate_daily_from_billing() {
    assert!(is_daily_quota("Rate limit exceeded: free-models-per-day"));
    assert!(!is_daily_quota("Insufficient credits"));
    assert!(is_billing_exhausted("Insufficient credits"));
    assert!(!is_billing_exhausted(
        "Rate limit exceeded: free-models-per-day"
    ));
}
