# UJANI Public AI — User Help & Support

> **Document status:** First user-guide draft for the pre-alpha / controlled-preview application. This guide describes currently documented behaviour, not a promise that every feature is production-ready. Check the [implementation status](IMPLEMENTATION_STATUS.md) and [release gates](PROJECT_STATUS_AND_RELEASE_GATES.md) for the exact build you use.

## 1. What is UJANI Public AI?

UJANI Public AI is a free, open-source, local-first desktop AI application. Its goal is to help people use computing resources already available on their own devices. Local execution is preferred; external AI assistance is optional and must be explicitly approved for the task.

UJANI is not a UJANI-hosted AI service. The locally supported core does not require a UJANI subscription or a UJANI-operated inference server.

## 2. Before you start

- Use a build intended for your operating system and obtain it from a source you trust.
- The current project is pre-alpha / controlled preview. Unsigned preview installers are not equivalent to signed production releases.
- For local model inference, install Ollama separately. UJANI does not bundle Ollama or model weights.
- Keep Ollama bound to the local loopback interface; do not expose its API to an untrusted network.
- Review the model's licence, download size, storage use and hardware requirements before installing it.
- Keep your operating system and its security protections up to date.

## 3. First use: local model setup

1. Install and start Ollama using its official instructions.
2. Confirm that its service is available only on the local device (normally `127.0.0.1:11434`).
3. Install a compatible model using your trusted Ollama workflow. UJANI-managed model pulls are currently fail-closed/disabled pending artifact-provenance and disk-preflight guarantees.
4. Open UJANI and refresh the local model inventory.
5. Review the model identity, reported capabilities and any unknown hardware or metadata fields.
6. Select a model explicitly. Do not assume that a model will be downloaded, started or silently substituted by UJANI.

If no compatible model is installed, model-powered local tasks may be unavailable. This does not mean the application should silently switch to a cloud provider or a mock response.

On first launch, the Quick Start guide walks through checking the device, reviewing installed local models and opening a task. It does not start Ollama, download models, run inference or send prompts. It shows runtime/model status only after you request a check. You can hide the guide and reopen it later from Help & Support; only that display preference is stored locally.

## 4. Local work, privacy and external assistance

- Prefer local tools and local models when they are suitable.
- Read the selected execution-mode description before starting a task.
- A task that needs a cloud provider requires a separate, task-scoped approval. Review the provider/recipient and information to be sent before approving.
- Do not approve transfer of a complete file or task when a smaller excerpt or subtask is sufficient.
- Declining external assistance should not be treated as permission to send the task elsewhere.
- Fortress is intended to be local-only, but do not interpret its name as proof of operating-system-enforced isolation. That isolation remains a release gate.
- Worker and Partner are preview-only; do not rely on them as production distributed-compute features.

See [Execution Modes](EXECUTION-MODES.md) for exact mode semantics and limitations.

## 5. Common tasks and current limitations

The desktop prototype documents bounded local text/document workflows, selected-PDF text extraction, local search, model-assisted chat/summarisation/translation where a compatible local model is available, and opt-in encrypted task history.

Important limitations:
- Scanned-PDF OCR and image understanding are not implemented as general production workflows.
- The graph planner validates allow-listed workflow steps; it does not execute arbitrary graphs.
- Browser translation is a manual external option; UJANI does not automatically send text to a browser service.
- Task-history metadata is not encrypted in the same way as prompt/output fields; history recording is off by default.
- Model pulls managed by UJANI are disabled until their provenance and storage preflight requirements are met.
- Feature availability can differ by operating system and build. Consult the version-specific release notes and platform support page.

## 6. Troubleshooting

### UJANI cannot connect to the local model

1. Check that Ollama is installed and running.
2. Confirm that its local API is listening on the expected loopback address and port.
3. Confirm that a model is installed and that its identifier is valid.
4. Refresh UJANI's model inventory.
5. Do not expose Ollama on a LAN or disable security controls to make the connection work.

### A model or task is unavailable

Check the model's runtime, capability and hardware requirements. Treat missing or unknown metadata conservatively. Select another installed model yourself; UJANI should not silently switch models or download one.

### A task is slow or appears frozen

Wait briefly for a bounded operation to finish, then use the task's available cancel control. If the UI remains unresponsive, record the application version, operating system/version, task type, approximate time, whether cancellation was attempted, and a redacted error message. Do not include prompts, document contents, credentials, private paths or personal data in a public issue.

### A document or file is not found

Check that the correct file or folder was selected and that the operating-system account has permission to read it. Avoid granting broad filesystem permissions as a workaround. Do not use files from untrusted sources.

### History is empty

Task history is optional and off by default. Check its setting. A read-only lookup should not create history storage when history is disabled.

## 7. Privacy and security checklist

- Approve only the specific operation and data scope you intend.
- Never share API keys, passwords, recovery codes, private keys or authentication cookies in support requests.
- Do not paste confidential prompts, documents, logs or screenshots into public issues.
- Keep the app and operating system updated from trusted sources.
- Do not assume a feature is isolated, encrypted or production-ready unless the version-specific documentation explicitly says so.
- Report suspected vulnerabilities privately using [SECURITY.md](../SECURITY.md), not a public bug report.

## 8. Getting help and reporting a problem

For a reproducible software issue, use the repository's [GitHub Issues](https://github.com/asifshadab33/UJANI-PUBLIC-AI-/issues). Before filing:
1. Search for an existing issue.
2. State the app version or commit, OS/version, exact steps, expected result and actual result.
3. Include a short, redacted error message where useful.
4. State whether the issue is repeatable and whether it began after an update.
5. Remove personal data, file contents, tokens, credentials, private IPs and sensitive paths.

For a suspected security vulnerability, follow [SECURITY.md](../SECURITY.md) and use its private reporting instructions.

## 9. Frequently asked questions

**Does UJANI require a subscription?**  
The project intends the upstream Public AI core to remain freely available under its open-source licence. Third-party services or providers may have their own fees.

**Does UJANI send my prompts to the cloud automatically?**  
No automatic cloud fallback is intended. External assistance requires explicit task-scoped approval. Review the approval details before proceeding.

**Does UJANI include Ollama or AI models?**  
No. Ollama and model weights are installed separately.

**Does Fortress prove that the operating system is isolated from the network?**  
No. Do not treat the mode name as proof of OS-enforced isolation; this remains a release gate.

**Can UJANI use other people's computers?**  
Public AI is designed for personal-device use. It is not a public marketplace or anonymous peer network.

**Is this a production release?**  
No. The project is currently pre-alpha / controlled preview. See the current release gates.

## 10. Documentation maintenance

This guide must be updated when onboarding, UI labels, model/runtime requirements, privacy behaviour, supported platforms, troubleshooting steps or support channels change. Every statement about availability must be checked against the exact release/commit. Planned or disabled features must remain labelled as such.
