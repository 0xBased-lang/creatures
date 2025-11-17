# CREATURE × Claude Code Integration Guide
**Harness Multi-Agent Intelligence in Your Development Workflow**

---

## Overview

This guide shows you how to integrate CREATURE's multi-agent colony intelligence into Claude Code using the Model Context Protocol (MCP). You'll be able to use colony-based analysis directly in your development conversations.

## Architecture

```
┌─────────────────┐
│  Claude Code    │
│                 │
│  "Analyze this  │
│   codebase"     │
└────────┬────────┘
         │ MCP Protocol
         ▼
┌─────────────────┐
│  MCP Server     │
│  (Node.js)      │
│                 │
│  - Tool routing │
│  - Config mgmt  │
└────────┬────────┘
         │ Spawn Process
         ▼
┌─────────────────┐
│  CREATURE       │
│  (Rust binary)  │
│                 │
│  - Colony mgmt  │
│  - LLM calls    │
│  - Analysis     │
└─────────────────┘
```

## Quick Start (5 minutes)

### Step 1: Build CREATURE

```bash
cd creature
cargo build --release --features budget-mode

# Verify it works
./target/release/creature --help
```

### Step 2: Create MCP Server

```bash
mkdir creature-mcp
cd creature-mcp
npm init -y
npm install @modelcontextprotocol/sdk
```

Create `src/index.ts`:

```typescript
#!/usr/bin/env node

import { Server } from "@modelcontextprotocol/sdk/server/index.js";
import { StdioServerTransport } from "@modelcontextprotocol/sdk/server/stdio.js";
import { spawn } from "child_process";
import { CallToolRequestSchema, ListToolsRequestSchema } from "@modelcontextprotocol/sdk/types.js";

// Path to compiled CREATURE binary
const CREATURE_BIN = "/path/to/creature/target/release/creature";

const server = new Server(
  {
    name: "creature-colony",
    version: "1.0.0",
  },
  {
    capabilities: {
      tools: {},
    },
  }
);

// Define available tools
server.setRequestHandler(ListToolsRequestSchema, async () => {
  return {
    tools: [
      {
        name: "analyze_codebase",
        description: "Use a multi-agent colony to analyze codebase architecture, patterns, and issues",
        inputSchema: {
          type: "object",
          properties: {
            path: {
              type: "string",
              description: "Path to the repository to analyze",
            },
            mission: {
              type: "string",
              description: "What the colony should focus on (e.g., 'security analysis', 'architecture review')",
            },
            budget: {
              type: "string",
              enum: ["ultra", "moderate", "standard"],
              description: "Budget level (ultra=$0.10, moderate=$0.50, standard=$2.00)",
              default: "moderate",
            },
          },
          required: ["path", "mission"],
        },
      },
      {
        name: "review_code",
        description: "Multi-perspective code review from security, performance, and readability angles",
        inputSchema: {
          type: "object",
          properties: {
            diff: {
              type: "string",
              description: "Git diff or code snippet to review",
            },
            aspects: {
              type: "array",
              items: {
                type: "string",
                enum: ["security", "performance", "readability", "architecture", "testing"],
              },
              description: "Which aspects to review",
            },
            budget: {
              type: "string",
              enum: ["ultra", "moderate"],
              default: "moderate",
            },
          },
          required: ["diff"],
        },
      },
      {
        name: "generate_tests",
        description: "Generate diverse test cases using multi-agent approach",
        inputSchema: {
          type: "object",
          properties: {
            code: {
              type: "string",
              description: "Code to generate tests for",
            },
            test_count: {
              type: "number",
              description: "Number of test cases to generate",
              default: 5,
            },
            budget: {
              type: "string",
              enum: ["ultra", "moderate"],
              default: "moderate",
            },
          },
          required: ["code"],
        },
      },
      {
        name: "explore_api_designs",
        description: "Generate and evaluate multiple API design alternatives",
        inputSchema: {
          type: "object",
          properties: {
            requirements: {
              type: "string",
              description: "API requirements and constraints",
            },
            alternatives: {
              type: "number",
              description: "Number of alternative designs to generate",
              default: 3,
            },
            budget: {
              type: "string",
              enum: ["moderate", "standard"],
              default: "moderate",
            },
          },
          required: ["requirements"],
        },
      },
    ],
  };
});

// Handle tool calls
server.setRequestHandler(CallToolRequestSchema, async (request) => {
  const { name, arguments: args } = request.params;

  try {
    switch (name) {
      case "analyze_codebase": {
        const result = await runCreatureTask("codebase_explorer", {
          path: args.path,
          mission: args.mission || "Analyze architecture and patterns",
          budget: args.budget || "moderate",
        });
        return {
          content: [
            {
              type: "text",
              text: formatCodebaseReport(result),
            },
          ],
        };
      }

      case "review_code": {
        const result = await runCreatureTask("code_reviewer", {
          diff: args.diff,
          aspects: args.aspects || ["security", "performance", "readability"],
          budget: args.budget || "moderate",
        });
        return {
          content: [
            {
              type: "text",
              text: formatReviewReport(result),
            },
          ],
        };
      }

      case "generate_tests": {
        const result = await runCreatureTask("test_generator", {
          code: args.code,
          test_count: args.test_count || 5,
          budget: args.budget || "moderate",
        });
        return {
          content: [
            {
              type: "text",
              text: formatTestReport(result),
            },
          ],
        };
      }

      case "explore_api_designs": {
        const result = await runCreatureTask("api_designer", {
          requirements: args.requirements,
          alternatives: args.alternatives || 3,
          budget: args.budget || "moderate",
        });
        return {
          content: [
            {
              type: "text",
              text: formatAPIReport(result),
            },
          ],
        };
      }

      default:
        throw new Error(`Unknown tool: ${name}`);
    }
  } catch (error) {
    return {
      content: [
        {
          type: "text",
          text: `Error: ${error.message}`,
        },
      ],
      isError: true,
    };
  }
});

// Run CREATURE as subprocess
async function runCreatureTask(task: string, params: any): Promise<any> {
  return new Promise((resolve, reject) => {
    const args = [
      "--task", task,
      "--params", JSON.stringify(params),
      "--output-format", "json",
    ];

    const proc = spawn(CREATURE_BIN, args);
    let stdout = "";
    let stderr = "";

    proc.stdout.on("data", (data) => {
      stdout += data.toString();
    });

    proc.stderr.on("data", (data) => {
      stderr += data.toString();
    });

    proc.on("close", (code) => {
      if (code !== 0) {
        reject(new Error(`CREATURE exited with code ${code}: ${stderr}`));
      } else {
        try {
          resolve(JSON.parse(stdout));
        } catch (e) {
          reject(new Error(`Failed to parse CREATURE output: ${e.message}`));
        }
      }
    });

    // Timeout after 5 minutes
    setTimeout(() => {
      proc.kill();
      reject(new Error("CREATURE task timed out"));
    }, 300000);
  });
}

// Format reports
function formatCodebaseReport(result: any): string {
  return `
# 🔍 Codebase Analysis Report

**Files Analyzed:** ${result.files_analyzed}
**Total Complexity:** ${result.total_complexity}
**Estimated Cost:** $${result.cost_estimate.toFixed(2)}

## Summary

${result.summary}

## Key Insights

${result.insights.map((i: any, idx: number) => `
### ${idx + 1}. ${i.file}
- **Complexity:** ${i.complexity}
- **Purpose:** ${i.purpose}
- **Patterns:** ${i.patterns.join(", ")}
${i.issues.length > 0 ? `- **Issues:** ${i.issues.join("; ")}` : ""}
`).join("\n")}

## Recommendations

${result.recommendations?.join("\n- ") || "None"}

---
*Generated by CREATURE multi-agent colony*
`;
}

function formatReviewReport(result: any): string {
  return `
# 👀 Code Review Report

**Aspects Reviewed:** ${result.aspects.join(", ")}
**Estimated Cost:** $${result.cost_estimate.toFixed(2)}

${result.reviews.map((r: any) => `
## ${r.aspect.toUpperCase()} Review

**Score:** ${r.score}/10
**Confidence:** ${r.confidence}

${r.comments.map((c: any) => `
### ${c.severity.toUpperCase()}: ${c.title}
${c.description}

\`\`\`
${c.code_snippet}
\`\`\`

**Suggestion:** ${c.suggestion}
`).join("\n")}
`).join("\n")}

---
*Generated by CREATURE multi-agent colony*
`;
}

function formatTestReport(result: any): string {
  return `
# 🧪 Generated Test Cases

**Tests Generated:** ${result.test_count}
**Coverage:** ${result.estimated_coverage}%
**Estimated Cost:** $${result.cost_estimate.toFixed(2)}

${result.tests.map((t: any, idx: number) => `
## Test ${idx + 1}: ${t.name}

**Type:** ${t.type}
**Priority:** ${t.priority}

\`\`\`${t.language || "rust"}
${t.code}
\`\`\`

**Rationale:** ${t.rationale}
`).join("\n")}

---
*Generated by CREATURE multi-agent colony*
`;
}

function formatAPIReport(result: any): string {
  return `
# 🎨 API Design Alternatives

**Alternatives Generated:** ${result.alternatives.length}
**Estimated Cost:** $${result.cost_estimate.toFixed(2)}

${result.alternatives.map((alt: any, idx: number) => `
## Alternative ${idx + 1}: ${alt.name}

**Style:** ${alt.style}
**Score:** ${alt.score}/10

### Description
${alt.description}

### Pros
${alt.pros.map((p: string) => `- ${p}`).join("\n")}

### Cons
${alt.cons.map((c: string) => `- ${c}`).join("\n")}

### Sample Endpoints
\`\`\`
${alt.sample_endpoints.join("\n")}
\`\`\`
`).join("\n")}

## Recommendation

${result.recommendation}

---
*Generated by CREATURE multi-agent colony*
`;
}

// Start server
async function main() {
  const transport = new StdioServerTransport();
  await server.connect(transport);
  console.error("CREATURE MCP server running on stdio");
}

main().catch((error) => {
  console.error("Fatal error:", error);
  process.exit(1);
});
```

### Step 3: Build MCP Server

```bash
npm install typescript @types/node --save-dev
npx tsc --init

# Update tsconfig.json
cat > tsconfig.json << 'EOF'
{
  "compilerOptions": {
    "target": "ES2022",
    "module": "Node16",
    "moduleResolution": "Node16",
    "outDir": "./build",
    "rootDir": "./src",
    "strict": true,
    "esModuleInterop": true
  }
}
EOF

# Compile
npx tsc

# Test
node build/index.js
```

### Step 4: Configure Claude Code

Add to your Claude Code settings:

**macOS:** `~/Library/Application Support/Claude/claude_desktop_config.json`
**Windows:** `%APPDATA%\Claude\claude_desktop_config.json`
**Linux:** `~/.config/Claude/claude_desktop_config.json`

```json
{
  "mcpServers": {
    "creature": {
      "command": "node",
      "args": ["/path/to/creature-mcp/build/index.js"],
      "env": {
        "OPENROUTER_API_KEY": "sk-or-v1-...",
        "CREATURE_BUDGET": "moderate"
      }
    }
  }
}
```

### Step 5: Test Integration

Restart Claude Code, then try:

```
User: Use the creature tool to analyze this codebase
Claude: I'll use the multi-agent colony to analyze your codebase.

[Calls mcp__creature__analyze_codebase]

Parameters:
- path: /current/project
- mission: "Understand architecture and identify patterns"
- budget: "moderate"

[Colony spawns, runs analysis...]

Here's what the colony discovered:

# Codebase Analysis Report

**Files Analyzed:** 23
**Total Complexity:** 456
**Estimated Cost:** $0.35

## Summary

The codebase follows a modular architecture with clear separation...
[continues with insights from multiple agent perspectives]
```

---

## Usage Examples

### Example 1: Architecture Analysis

```
User: I need to understand how the authentication system works in this repo

Claude: I'll deploy a colony to analyze the authentication architecture.

[Uses creature.analyze_codebase]
- Mission: "Map authentication flow and security patterns"
- Budget: moderate ($0.50)

Result: Multiple cells explored from different angles:
- Cell 1 (Security focus): Found JWT implementation in auth/tokens.rs
- Cell 2 (Integration focus): Traced flow through middleware
- Cell 3 (Coherence focus): Identified consistent pattern usage
```

### Example 2: Security Review

```
User: Review this PR for security issues

[paste PR diff]

Claude: I'll use the creature colony for multi-perspective security review.

[Uses creature.review_code]
- Aspects: ["security", "performance"]
- Budget: moderate ($0.30)

Result:
SECURITY Cell found:
- SQL injection risk in line 45
- Missing input validation on user endpoint

PERFORMANCE Cell found:
- N+1 query pattern in user lookup
- Unnecessary cloning in hot path
```

### Example 3: Test Generation

```
User: Generate comprehensive tests for this function

[paste function]

Claude: I'll spawn a test generation colony.

[Uses creature.generate_tests]
- test_count: 8
- budget: moderate ($0.20)

Generated 8 diverse test cases:
1. Happy path (Cell: High Coherence)
2. Edge case: empty input (Cell: High Resilience)
3. Edge case: max values (Cell: High Resilience)
4. Performance test (Cell: High Efficiency)
5. Integration test (Cell: High Integration)
...
```

---

## Budget Management

### Cost Control in MCP Server

```typescript
// Add budget tracking
let dailySpent = 0;
let dailyLimit = 10.0; // $10/day

async function runCreatureTask(task: string, params: any): Promise<any> {
  // Check budget before running
  const estimatedCost = estimateTaskCost(task, params);

  if (dailySpent + estimatedCost > dailyLimit) {
    throw new Error(
      `Budget exceeded: $${dailySpent.toFixed(2)}/$${dailyLimit.toFixed(2)} spent today. ` +
      `This task would cost ~$${estimatedCost.toFixed(2)}.`
    );
  }

  const result = await runTask(task, params);

  // Track actual cost
  dailySpent += result.actual_cost;

  return result;
}

function estimateTaskCost(task: string, params: any): number {
  const baseCosts = {
    codebase_explorer: { ultra: 0.10, moderate: 0.50, standard: 2.00 },
    code_reviewer: { ultra: 0.05, moderate: 0.20, standard: 1.00 },
    test_generator: { ultra: 0.05, moderate: 0.15, standard: 0.50 },
    api_designer: { moderate: 0.30, standard: 1.50 },
  };

  return baseCosts[task]?.[params.budget] || 0.50;
}
```

### User Notifications

```typescript
// Warn user about costs
function formatCodebaseReport(result: any): string {
  let warning = "";

  if (result.cost_estimate > 1.0) {
    warning = `\n⚠️ **High Cost Alert:** This analysis cost $${result.cost_estimate.toFixed(2)}\n`;
  }

  return `${warning}
# Codebase Analysis Report
...
  `;
}
```

---

## Advanced: Streaming Results

For long-running analyses, stream partial results:

```typescript
import { EventEmitter } from "events";

class CreatureRunner extends EventEmitter {
  async runStreamingTask(task: string, params: any) {
    const proc = spawn(CREATURE_BIN, [...args, "--stream"]);

    proc.stdout.on("data", (data) => {
      // Parse JSON lines
      const lines = data.toString().split("\n");
      for (const line of lines) {
        if (line.trim()) {
          const event = JSON.parse(line);
          this.emit("progress", event);
        }
      }
    });

    // ... rest of implementation
  }
}

// In MCP server
server.setRequestHandler(CallToolRequestSchema, async (request) => {
  if (request.params.name === "analyze_codebase") {
    const runner = new CreatureRunner();

    // Stream progress updates
    runner.on("progress", (event) => {
      // Send progress notification
      console.error(`Progress: ${event.message}`);
    });

    const result = await runner.runStreamingTask("codebase_explorer", args);
    // ... return result
  }
});
```

---

## Troubleshooting

### Issue: MCP Server Not Connecting

```bash
# Test manually
echo '{"jsonrpc":"2.0","method":"tools/list","id":1}' | node build/index.js

# Should output tools list
```

### Issue: CREATURE Binary Not Found

```bash
# Verify path
ls -la /path/to/creature/target/release/creature

# Make executable
chmod +x /path/to/creature/target/release/creature

# Test directly
/path/to/creature/target/release/creature --help
```

### Issue: API Key Not Working

```bash
# Verify env var
echo $OPENROUTER_API_KEY

# Test with CREATURE directly
export OPENROUTER_API_KEY="sk-..."
./creature --task test
```

---

## Performance Tips

1. **Cache colony results** - Similar analyses shouldn't re-run
2. **Use ultra budget by default** - Only upgrade when needed
3. **Batch operations** - Analyze multiple files together
4. **Limit scope** - Don't analyze entire huge repos

---

## Next Steps

1. ✅ Set up MCP server
2. ✅ Test with simple analysis
3. ✅ Configure budget limits
4. 🔄 Create custom tools for your workflow
5. 🔄 Add caching layer
6. 🔄 Integrate with CI/CD

---

## Cost Summary

| Operation | Budget | Cost | Time |
|-----------|--------|------|------|
| Small repo analysis | ultra | $0.10 | 30s |
| Medium repo analysis | moderate | $0.50 | 2min |
| PR review (3 aspects) | moderate | $0.30 | 1min |
| Test generation (5 tests) | moderate | $0.15 | 45s |
| API design (3 alternatives) | moderate | $0.30 | 90s |

**Typical daily usage:** $2-5 for active development
**Monthly:** $50-100 for team (compare to $200+ for other AI tools)

---

**You now have multi-agent intelligence integrated into your Claude Code workflow! 🎉**
