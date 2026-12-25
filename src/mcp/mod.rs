//! The harness plugin's MCP server, `bmo-artifact mcp` (`docs/api.md`, "The harness plugin"): the tools over
//! the service one client reaches, each call made through that client. The same tools are the entries of the
//! tool a tool host places (`hosted`).

pub mod hosted;
pub mod tool;
pub mod tools;

use std::sync::Arc;

use bmo_app_mcp::{About, McpTool, Server};
use bmo_app_openapi::generated;
use rmcp::model::{CallToolResult, ContentBlock, Tool};
use schemars::Schema;
use schemars::generate::{Contract, SchemaGenerator};
use serde_json::Value;

use crate::client::ArtifactClient;
use tool::{ArtifactTool, ToolFailure, tools};

/// What a harness does first with the server, which the OpenAPI document's `x-harness` states too.
pub const ENTRY: &str = "A harness files what it wrote with artifact_file, finds earlier documents with \
  artifact_search, and hands a reader a link with artifact_share.";

/// What the server tells a harness of itself when it starts.
const INSTRUCTIONS: &str = "Keeps documents, finds them again and shares them by link. File a markdown \
  record or learning book, or an HTML page, with artifact_file; find documents with artifact_search or list \
  them with artifact_documents; read one with artifact_document and its file with artifact_content; rewrite \
  it with artifact_rewrite and attach files with artifact_attach; hand a reader a link with artifact_share, \
  guard one with a password with artifact_share_password, list links with artifact_shares and end one with \
  artifact_unshare; bring a web page in whole with artifact_import. A refusal comes back as a tool error \
  carrying the service's status, code and sentence.";

impl McpTool for ArtifactTool {
  type Client = ArtifactClient;

  fn name(&self) -> &'static str {
    self.name
  }

  fn description(&self) -> &'static str {
    self.description
  }

  fn input(&self, generator: &mut SchemaGenerator) -> Schema {
    self.input(generator)
  }

  fn output(&self, generator: &mut SchemaGenerator) -> Schema {
    self.output(generator)
  }

  async fn call(&self, client: &ArtifactClient, arguments: Value) -> Result<Value, Value> {
    self.call(client.clone(), arguments).await.map_err(|failure| failure.content())
  }
}

/// The server over the service the client reaches.
pub fn server(client: ArtifactClient) -> Server<ArtifactTool> {
  let about = About {
    name: "bmo-artifact",
    version: crate::VERSION,
    instructions: INSTRUCTIONS,
    input: || Contract::Deserialize,
    output: || Contract::Serialize,
    missing: |name| format!("there is no tool {name}"),
  };

  Server::new(about, client, tools())
}

/// One tool as MCP lists it, its input and output each a schema of its own with its definitions inside: the input
/// as a caller may write it, an argument the tool reads with a default left optional, and the output as the service
/// answers it.
pub fn listed(tool: &ArtifactTool) -> Tool {
  let input = generated(Contract::Deserialize, |generator| tool.input(generator));
  let output = generated(Contract::Serialize, |generator| tool.output(generator));
  let mut listed = Tool::new(tool.name, tool.description, input);

  listed.output_schema = Some(Arc::new(output));
  listed
}

/// A failed call as a tool error whose text is the failure's content. It carries no structured content, which
/// would be read against the tool's output schema.
pub(crate) fn failed(failure: &ToolFailure) -> CallToolResult {
  CallToolResult::error(vec![ContentBlock::text(failure.content().to_string())])
}

/// Serves the tools on standard input and output until the harness ends the session.
pub async fn serve(client: ArtifactClient) -> Result<(), String> {
  bmo_app_mcp::serve(server(client)).await
}
