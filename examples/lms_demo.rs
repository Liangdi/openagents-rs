//! LMS (Language Model Service) Demo Example
//!
//! This example demonstrates how to use the LMS providers for different
//! model services including OpenAI, Anthropic, Bedrock, and Gemini.

#[cfg(feature = "lms")]
use openagents_rs::lms::{
    BaseModelProvider, OpenAIProvider, AnthropicProvider,
    BedrockProvider, GeminiProvider, SimpleGenericProvider,
    ModelProviderConfig, ToolDefinition, ToolParameters,
    Message, MessageRole,
};

#[cfg(not(feature = "lms"))]
fn main() {
    println!("❌ LMS feature is not enabled!");
    println!("💡 Run with: cargo run --example lms_demo --features lms");
}

#[cfg(feature = "lms")]
#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // Initialize tracing
    tracing_subscriber::fmt()
        .with_env_filter(tracing_subscriber::EnvFilter::from_default_env())
        .init();

    println!("🤖 LMS (Language Model Service) Demo Example");
    println!("============================================");

    // Example messages
    let messages = vec![
        Message::new(MessageRole::System, "You are a helpful assistant."),
        Message::new(MessageRole::User, "Hello! Can you help me with Rust programming?"),
    ];

    // Example tool for function calling
    let tools = vec![ToolDefinition {
        name: "get_current_time".to_string(),
        description: "Get the current time".to_string(),
        parameters: ToolParameters {
            param_type: "object".to_string(),
            properties: std::collections::HashMap::new(),
            required: vec![],
        },
    }];

    // Test different providers
    println!("\n📋 Testing LMS Providers:");
    println!("========================");

    // Test Generic Provider (OpenAI-compatible)
    println!("\n1️⃣  Testing Generic Provider (OpenAI-compatible):");
    test_generic_provider(&messages, Some(&tools)).await?;

    // Test OpenAI Provider
    println!("\n2️⃣  Testing OpenAI Provider:");
    test_openai_provider(&messages, Some(&tools)).await?;

    // Test Anthropic Provider
    println!("\n3️⃣  Testing Anthropic Provider:");
    test_anthropic_provider(&messages, Some(&tools)).await?;

    // Test Bedrock Provider
    println!("\n4️⃣  Testing Bedrock Provider:");
    test_bedrock_provider(&messages, Some(&tools)).await?;

    // Test Gemini Provider
    println!("\n5️⃣  Testing Gemini Provider:");
    test_gemini_provider(&messages, Some(&tools)).await?;

    println!("\n✅ LMS demo completed successfully!");
    Ok(())
}

#[cfg(feature = "lms")]
async fn test_generic_provider(
    messages: &[Message],
    tools: Option<&[ToolDefinition]>
) -> anyhow::Result<()> {
    let config = ModelProviderConfig::new()
        .api_base("https://api.openai.com/v1")
        .api_key("your-api-key-here")
        .timeout(30);

    match SimpleGenericProvider::new("gpt-3.5-turbo", &config) {
        Ok(provider) => {
            println!("   ✅ Generic provider created successfully");
            println!("   📊 Model: {}", provider.model_info().name);
            println!("   🔧 Provider: {}", provider.model_info().provider);
            println!("   🎯 Function calling: {}", provider.model_info().supports_function_calling);
            println!("   🌊 Streaming: {}", provider.model_info().supports_streaming);

            // Note: Actual API call would require real credentials
            println!("   💡 To test actual API calls, set real API credentials");
        }
        Err(e) => {
            println!("   ❌ Failed to create generic provider: {}", e);
        }
    }

    Ok(())
}

#[cfg(feature = "lms")]
async fn test_openai_provider(
    messages: &[Message],
    tools: Option<&[ToolDefinition]>
) -> anyhow::Result<()> {
    let config = ModelProviderConfig::new()
        .api_key("your-openai-api-key-here")
        .timeout(30);

    match OpenAIProvider::new("gpt-4o-mini", &config) {
        Ok(provider) => {
            println!("   ✅ OpenAI provider created successfully");
            println!("   📊 Model: {}", provider.model_info().name);
            println!("   🔧 Provider: {}", provider.model_info().provider);
            println!("   🎯 Function calling: {}", provider.model_info().supports_function_calling);
            println!("   🌊 Streaming: {}", provider.model_info().supports_streaming);
            println!("   👁️  Vision: {}", provider.model_info().supports_vision);
            println!("   💡 To test actual API calls, set OPENAI_API_KEY environment variable");
        }
        Err(e) => {
            println!("   ❌ Failed to create OpenAI provider: {}", e);
        }
    }

    Ok(())
}

#[cfg(feature = "lms")]
async fn test_anthropic_provider(
    messages: &[Message],
    tools: Option<&[ToolDefinition]>
) -> anyhow::Result<()> {
    let config = ModelProviderConfig::new()
        .api_key("your-anthropic-api-key-here")
        .timeout(30);

    match AnthropicProvider::new("claude-3-5-sonnet-20241022", &config) {
        Ok(provider) => {
            println!("   ✅ Anthropic provider created successfully");
            println!("   📊 Model: {}", provider.model_info().name);
            println!("   🔧 Provider: {}", provider.model_info().provider);
            println!("   🎯 Function calling: {}", provider.model_info().supports_function_calling);
            println!("   🌊 Streaming: {}", provider.model_info().supports_streaming);
            println!("   👁️  Vision: {}", provider.model_info().supports_vision);
            println!("   💡 To test actual API calls, set ANTHROPIC_API_KEY environment variable");
        }
        Err(e) => {
            println!("   ❌ Failed to create Anthropic provider: {}", e);
        }
    }

    Ok(())
}

#[cfg(feature = "lms")]
async fn test_bedrock_provider(
    messages: &[Message],
    tools: Option<&[ToolDefinition]>
) -> anyhow::Result<()> {
    let config = ModelProviderConfig::new()
        .api_key("your-aws-access-key-here")
        .region("us-east-1")
        .timeout(30);

    match BedrockProvider::new("anthropic.claude-3-5-sonnet-20241022-v2:0", &config) {
        Ok(provider) => {
            println!("   ✅ Bedrock provider created successfully");
            println!("   📊 Model: {}", provider.model_info().name);
            println!("   🔧 Provider: {}", provider.model_info().provider);
            println!("   🎯 Function calling: {}", provider.model_info().supports_function_calling);
            println!("   🌊 Streaming: {}", provider.model_info().supports_streaming);
            println!("   👁️  Vision: {}", provider.model_info().supports_vision);
            println!("   💡 To test actual API calls, configure AWS credentials");
        }
        Err(e) => {
            println!("   ❌ Failed to create Bedrock provider: {}", e);
        }
    }

    Ok(())
}

#[cfg(feature = "lms")]
async fn test_gemini_provider(
    messages: &[Message],
    tools: Option<&[ToolDefinition]>
) -> anyhow::Result<()> {
    let config = ModelProviderConfig::new()
        .api_key("your-google-api-key-here")
        .timeout(30);

    match GeminiProvider::new("gemini-1.5-pro", &config) {
        Ok(provider) => {
            println!("   ✅ Gemini provider created successfully");
            println!("   📊 Model: {}", provider.model_info().name);
            println!("   🔧 Provider: {}", provider.model_info().provider);
            println!("   🎯 Function calling: {}", provider.model_info().supports_function_calling);
            println!("   🌊 Streaming: {}", provider.model_info().supports_streaming);
            println!("   👁️  Vision: {}", provider.model_info().supports_vision);
            println!("   💡 To test actual API calls, set GOOGLE_API_KEY environment variable");
        }
        Err(e) => {
            println!("   ❌ Failed to create Gemini provider: {}", e);
        }
    }

    Ok(())
}