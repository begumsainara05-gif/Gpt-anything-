# Privacy notice

**Status: preliminary technical notice for the GPT Anything community fork. It is not a legal review or a guarantee that every dependency and integration has been audited.** The project maintainers should review and update this notice before publishing a release.

Last updated: 2026-12-19

## What the application does

GPT Anything is a locally run desktop/Android application for inspecting software projects and files and using configurable AI services and external tools to help analyze or create projects. This repository does not establish a GPT Anything hosted account, cloud-sync, or application backend.

## Information processed on your device

Depending on the features you use, the application may read or create:
- Files, archives, images, source code, project metadata, and other material you explicitly select or make available to a project.
- Prompts, conversation history, generated output, and application settings.
- Provider configuration and credentials needed to connect to services you choose.
- Temporary working files created while importing, inspecting, or exporting content.

Selected files may be copied into temporary application storage so the application can process them. Temporary files may remain until cleaned up by the application or operating system. Do not select files containing information you do not want processed.

## AI providers and external tools

When you configure and use an AI provider, prompts and relevant conversation context may be transmitted to that provider. Depending on the task, model, and enabled features, the transmitted context may include selected text, source code, project files, or images.

If you configure a remote coding agent, MCP server, SSH host, or another external integration, information needed to perform the requested operation may also be sent to or made available to that service or host. Those services are operated by third parties, not by this project. Their privacy policies, security practices, and retention terms apply to information they receive.

Review the provider and integration settings before use. Do not send passwords, API keys, private personal information, confidential business material, or other sensitive data unless you have permission and understand the recipient's handling terms.

## Storage and sharing

The application is designed to run locally, but local execution does not mean all data stays on the device: configured providers and integrations can receive data as described above. Files you select may be read or copied for processing. Outputs may be written to locations you choose, including Android's system file picker destinations.

This notice does not claim that every operating system, dependency, provider, or integration stores credentials and temporary files in the same way. Review the platform-specific implementation and provider documentation for those details.

## Diagnostics and network activity

The application makes network requests when you use configured AI providers, remote agents, MCP servers, or other network-backed features. This notice does not make a blanket claim that the application or all dependencies perform no telemetry or diagnostics. A complete dependency and network-traffic audit has not been certified by this notice.

## Your choices

- Use only providers and integrations you trust.
- Avoid selecting sensitive files or sending confidential prompts.
- Remove provider credentials from the relevant provider settings when you no longer want the application to use them.
- Review the privacy and retention terms of each external provider or integration.
- Use operating-system file and application controls to manage files created by the application.

## Security and contact

This is an open-source community fork. No hosted support or privacy-request service is established by this notice. Report security issues privately to the repository maintainers rather than publishing exploit details in a public issue.

## Changes

This notice may change as the application, dependencies, and supported integrations change. Check this file for the latest repository version.
