# Mission conversation and planned AI provider options

See the [DESIGN-01S conversation specification](design/unified-command-workspace/CONVERSATION.md) for presentation. Existing provider policy and feature status below govern current capability and access.

**Status: alpha.13 mission conversation integrated within scoped owner acceptance. Provider connection proposals remain in design.** Updated 2026-12-07. Praetorium is an independent community project.

## Mission conversation in Objectives

The owner has selected the ChatGPT desktop/web experience as the visual benchmark for the entire future application, not just chat. See the [Praetorium design direction](PRAETORIUM_DESIGN_DIRECTION.md) for the scope, independent branding and design approval gates.

**Show conversation** opens a resizable right-hand panel in Objectives. Ask and Objectives share the session transcript, draft, pending response and Stop control. The panel identifies the active or selected inactive objective. A follow-up in Ask can continue that objective's conversation. Choose **New conversation** in Ask to start a separate topic. Earlier replies reflect the evidence available when they were written. The transcript lasts for the current app session. Saved objectives and mission progress continue to restore through the existing storage.

Supported mission questions use the same evidence as Objectives. Other questions can use the configured provider within existing permissions and budgets. If the commander enables contextual sharing, the provider can request a bounded, read-only summary for the conversation objective, including eligible current recommendations. Raw journals, account identifiers, credentials, private note text and Frontier payloads stay local. The assistant directs material changes to the existing preview and approval controls. The broader specialist, voice and permanent layout work remains planned.

The owner accepts the temporary functional interface, not the final chat presentation. At the later design gate, closely match the ChatGPT chat window's readable structured responses, interaction patterns and composer with independently implemented, appropriately licensed components. Preserve native mission grounding, explicit approvals and provider/usage boundaries. No claim of full feature parity or approved mockups.

## Planned connection choices

| Mode | What it uses | Status |
| --- | --- | --- |
| Native assistance | Local gameplay evidence and existing specialist services; no hosted model inference | Existing foundation; continued development |
| OpenAI API | A separately configured API key and API billing | Existing foundation |
| Sign in with ChatGPT | Optional authorized use of an eligible ChatGPT account's plan through OpenAI's official open-source integration | Planned; not implemented or verified |
| Local model | Compatible user-provided hardware and model runtime | Future option; not committed to a specific runtime |

We intend to retain API-key access alongside subscription sign-in, with a visible active provider, user-controlled model choices, separate conversational and proactive planning preferences where supported, and clear usage indicators. Native tracking should continue when hosted reasoning is disabled or unavailable. No automatic switch to separately billed API requests by default; any future paid fallback must be explicitly authorized. Local background planning will be opt-in and bounded, not a constant stream of model requests.

## Important ChatGPT plan and billing disclaimers

- Sign-in and permission to use a ChatGPT plan are distinct. Account, workspace, model, geography and rollout eligibility are controlled by OpenAI. Praetorium has not yet verified registration or inference for its own app.
- Eligible plan requests draw from the same allowance used by Work and Codex, or applicable credits. There is no documented selector to charge ordinary Chat usage instead. Gaming with Praetorium could reduce the usage available for your other agentic tasks.
- Subscription use is not unlimited or guaranteed free. OpenAI may permit credit usage if the account owner enables it; automatic credit purchases can incur additional charges. API-key usage is separately billed. No specific allowance, model, reset time, or price is promised.
- Where available, use ChatGPT Settings > Usage to inspect app usage and configure an app limit. This limits consumption of shared usage; it does not grant a separate allowance. Reauthentication does not restore spent usage.
- Sign-in does not import existing ChatGPT conversations or memories. Praetorium will manage its own conversation context and show which gameplay information is submitted to a hosted provider. Credentials and raw Frontier payloads must not be included in model prompts. Hosted requests are subject to the relevant provider terms and privacy policies; local conversation storage does not imply that hosted requests stay on the device.
- The official integration is in preview; supported models, tools and terms can change. Native audio/transcription and hosted background mode are not supported on the currently documented plan-usage path. Future voice support is separate.

## Delivery and verification

The alpha.13 candidate includes mission conversation and the PR #49 commercial presentation corrections. Original rationale can be incomplete for accepted missions. Hosted replay is partial and can lose earlier context when mission evidence changes. Scoped ordinary gameplay acceptance and PR #50 integration are complete; upstream reconciliation and outstanding evidence checks remain open. Subscription authentication and new provider connection options remain planned.

## Official references (checked 2026-12-07)

- [Using your ChatGPT plan in other apps and sites](https://help.openai.com/en/articles/20001542-using-your-chatgpt-plan-in-other-apps-and-sites)
- [Open-source ChatGPT plan usage](https://developers.openai.com/siwc/token-sharing-open-source)
- [Registration and sign-in](https://developers.openai.com/siwc/token-sharing-open-source/sign-in)
- [Models and inference](https://developers.openai.com/siwc/token-sharing-open-source/models-and-inference)
- [Preview limitations](https://developers.openai.com/siwc/token-sharing-open-source/preview-limitations)
- [OpenAI API pricing](https://openai.com/api/pricing/)
- [OpenAI terms and policies](https://openai.com/policies/)
