# UJANI Public AI

**Local intelligence first. Local execution by default. External assistance only when needed — with user control.**

UJANI Public AI is an open-source, device-first AI runtime concept. It aims to help people use the compute already available on their own computers and devices, while keeping data and decisions under their control.

> **Project status: pre-alpha / controlled preview.** The repository now contains a working Tauri 2 + Rust + React desktop prototype with real loopback-only Ollama inference, bounded local document/search workflows, explicit per-task BYOK cloud approval, local privacy/provenance controls, and a four-mode policy foundation. An Android ARM64 debug APK has been built in CI; Windows, macOS and Linux unsigned preview installers have also been produced. These are build artifacts, not a signed or production release. Installation and launch on physical devices, minimum-OS compatibility, independent security review, OS-enforced sandboxing and several planned integrations remain outstanding. See [the implementation status](docs/IMPLEMENTATION_STATUS.md), [the prioritised programme implementation register](docs/PROGRAMME-IMPLEMENTATION-REGISTER-2026-11-25.md), and [the release gates](docs/PROJECT_STATUS_AND_RELEASE_GATES.md).

## Project handbook

For a navigable guide to setup, build-from-zero instructions, architecture, native-command inventory, testing, troubleshooting, security and release procedures, see the [UJANI Public AI Project Handbook](docs/PROJECT-HANDBOOK.md).

### User help and support

For end-user setup, local model troubleshooting, privacy guidance, common questions and safe issue reporting, see the [UJANI Public AI User Help & Support Guide](docs/USER-HELP-AND-SUPPORT.md).

## Goals

- **Primary objective:** use computing resources already available on the user's device, and later explicitly trusted/authorised idle resources, to reduce avoidable dependence on central AI data centres and their electricity use.
- Discover available CPU, memory, GPU/NPU, storage, installed runtimes and model compatibility.
- Analyse a request and split it into independently verifiable tasks.
- Prefer local models and deterministic local tools when suitable.
- Request external/cloud help only for a specific subtask that cannot reasonably be completed locally.
- Share the minimum necessary information with an external service, only under the user's configured policy and consent.
- Keep permissions, resource budgets and destructive actions under explicit user control.
- Verify outputs and report what ran locally versus externally.

## Non-goals

- No public marketplace or anonymous network of other people's devices.
- No waking sleeping devices, silent background compute, or claiming energy savings without equivalent-workload measurement.
- No silent mining or background use of device resources.
- No unrestricted shell access for an AI model.
- No automatic upload of complete user tasks or files to a cloud service.

## Architecture at a glance

1. **Request intake** — receives a user request and its data-handling policy.
2. **Local analyser** — rules and/or a small local model classify the task.
3. **Capability registry** — records available resources, tools, models and permissions.
4. **Planner** — creates a typed task graph with explicit dependencies.
5. **Policy gate** — checks privacy, network, resource and approval requirements.
6. **Execution adapters** — invoke registered local tools or model runtimes.
7. **External assistance gateway** — optional, per-subtask, minimised and policy-gated.
8. **Verifier** — checks outputs and records provenance.
9. **User interface** — shows progress, resource use, approvals and execution location.

See [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md), [docs/RESOURCE-AWARE-EXECUTION.md](docs/RESOURCE-AWARE-EXECUTION.md), [docs/ENERGY-IMPACT-METHODOLOGY.md](docs/ENERGY-IMPACT-METHODOLOGY.md) and [ROADMAP.md](ROADMAP.md).

## Desktop prototype

The Tauri 2 desktop prototype is in [`apps/desktop`](apps/desktop/README.md). It includes a four-mode policy preview, a loopback-only Ollama adapter for real local inference in Fortress and Smart modes, bounded in-memory text-file analysis, selected-PDF text extraction, local Ollama summarisation and translation, a read-only computer resource/OS-locale panel, basic image-header inspection, a versioned local workflow-graph planning preview, and opt-in SQLite task history with bounded retention, AES-256-GCM encrypted prompt/output fields and deletion controls, plus cancellable local chat and approved cloud requests with stage events and bounded timeout recovery, and an Ed25519-signed task-envelope protocol foundation for future bounded workflows. The graph planner validates allow-listed steps and dependencies but does not yet execute arbitrary graphs. Browser translation is a manual external option only; no text is sent automatically. Worker's approved cloud-plan/local-compute gateway, Partner's bounded local/cloud iteration gateway, OS-enforced Fortress isolation, browser automation, scanned-PDF OCR/vision, verified GPU/NPU scheduling, and production sandboxing are not implemented. Worker and Partner remain preview-only. See [the execution-mode contract](docs/EXECUTION-MODES.md) for the exact semantics and gates. Local history encryption is implemented for prompt/output fields when the OS credential vault is available; metadata remains plaintext and recording is off by default. The cloud provider gateway is a single remote API path, not a peer network. **Runtime prerequisite:** Ollama must be installed separately; it is not bundled in the UJANI installer. Users must install Ollama, start its local service and download a compatible model before local inference will work. See the app README for setup and limitations.

## Prototype core

The Rust crate in `crates/ujani-core` defines basic task, capability and execution-policy types plus a conservative routing decision. It deliberately does **not** execute commands, access files, discover hardware, or contact a cloud provider.

Run the tests:

```sh
cargo test --workspace
```

## Security principles

- Treat prompts, files, web pages and model output as untrusted input.
- Models may propose structured tasks; trusted application code validates them.
- Tools must be registered, typed and narrowly scoped.
- Enforce resource/network/filesystem limits outside the model.
- Require confirmation for destructive, publishing, messaging, purchasing or external data-transfer actions.
- Make local-only mode genuinely network-independent.
- Keep audit records understandable and allow users to revoke permissions.

Read [SECURITY.md](SECURITY.md) before reporting a vulnerability.

## Free core and open ecosystem commitment

UJANI Public AI is intended to remain freely obtainable and usable by ordinary individuals as a core application. The project does not require users to purchase a UJANI subscription, pay for a UJANI-hosted inference service, or depend on UJANI-operated AI data centres to use the locally supported core features.

The project welcomes independent developers, communities and companies building on the platform. They may offer their own modified editions, integrations, distribution, maintenance, security response, certification, deployment, support or other services and may charge for those offerings. Such offerings must respect the applicable licence and users' rights in the GPL-licensed code. A third party may charge for its own work or distribution; that does not make a paid third-party offering the only route to the freely available upstream core.

The project's maintainers should continue to publish the core source and available upstream builds without a user subscription, document security reporting and release practices, and make reasonable efforts to address serious vulnerabilities. This is a project commitment, not a promise of uninterrupted support or a substitute for independent security review. Contributions and redistribution must preserve the applicable GPL-3.0 notices and obligations; see [LICENSE](LICENSE).

No one should interpret this commitment as permission for silent background compute, undisclosed data transfer, or weakening local-first defaults. Ordinary users retain control over whether external assistance is used and what information leaves their device.

## Licensing

This repository currently includes the GNU General Public License v3.0. Contributions are expected to comply with that license; see [LICENSE](LICENSE).

## Legal and operational notice

Read [the legal and operational notice](docs/LEGAL-DISCLAIMER.md) together with the [GNU GPL v3.0 licence](LICENSE). The notice is informational and does not replace qualified legal review or applicable law.

## Contributing

See [CONTRIBUTING.md](CONTRIBUTING.md). Early contributions that are especially useful: platform capability detection, secure tool adapters, local model integration, reproducible benchmarks, threat modelling and usability testing.

## Relationship to UJANI Enterprise AI

UJANI Public AI is the personal-device project. [UJANI Enterprise AI](https://github.com/asifshadab33/UJANI-ENTERPRISE-AI) is a separate organisation-controlled project for enrolled company-owned or explicitly authorised devices. Enterprise scheduling must never be silently enabled in the personal product.
