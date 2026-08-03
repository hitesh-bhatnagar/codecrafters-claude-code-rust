use async_openai::{Client, config::OpenAIConfig};
use clap::Parser;
use serde_json::{Value, json};
use std::{env, process};
use serde::Deserialize;


#[derive(Deserialize, Debug)]
struct Arguments {
    path: String,
}


#[derive(Parser)]
#[command(author, version, about)]
struct Args {
    #[arg(short = 'p', long)]
    prompt: String,
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args = Args::parse();

    let base_url = env::var("OPENROUTER_BASE_URL")
        .unwrap_or_else(|_| "https://openrouter.ai/api/v1".to_string());

    let api_key = env::var("OPENROUTER_API_KEY").unwrap_or_else(|_| {
        eprintln!("OPENROUTER_API_KEY is not set");
        process::exit(1);
    });

    let config = OpenAIConfig::new()
        .with_api_base(base_url)
        .with_api_key(api_key);

    let client = Client::with_config(config);

    let tools = json!([
        {
            "type": "function",
            "function": {
                "name": "Read",
                "description": "Read and return the contents of a file",
                "parameters": {
                    "type": "object",
                    "properties": {
                        "path": {
                            "type": "string",
                            "description": "The path to the file to read"
                        }
                    },
                    "required": ["path"]
                }
            }
        }
    ]);

    let mut messages = vec![
        json!({"role": "user", "content": args.prompt})
    ];

    loop {
        let request_body = json!({
            "messages": messages,
            "model": "anthropic/claude-haiku-4.5",
            "tools": tools,
            
        });

        let response: Value = client.chat().create_byot(request_body).await?;

        let assistant_msg = response["choices"][0]["message"].clone();

        messages.push(assistant_msg.clone());
        
        if let Some(tool_calls) = assistant_msg["tool_calls"].as_array() {
            for tool_call in tool_calls {
                let args_str = tool_call["function"]["arguments"].as_str().unwrap();
                let parsed_args: Arguments = serde_json::from_str(args_str)?;

                let content = std::fs::read_to_string(&parsed_args.path)?;

                messages.push(json!({
                    "role": "tool",
                    "tool_call_id": tool_call["id"],
                    "content": content
                }));
            }

            
        } else {
            if let Some(content) = assistant_msg["content"].as_str() {
                println!("{}", content);
            }
            break;
        }
    }

    Ok(())
}
