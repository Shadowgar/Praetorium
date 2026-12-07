# Planned mission conversation and AI provider options

**Status: development proposal, not an available feature or release announcement.** Updated 2026-12-07. Praetorium is an independent community project, not an official OpenAI or Frontier product; no partnership or endorsement is implied.

## Objectives as a conversational command center

The owner has selected the ChatGPT desktop/web experience as the visual benchmark for the entire future application, not just chat. See the [Praetorium design direction](PRAETORIUM_DESIGN_DIRECTION.md) for the scope, independent branding and design approval gates.

We plan to bring the same AI assistant used by Ask into Objectives, with a persistent, resizable/collapsible conversation pane beside mission status, next action, progress, and earnings. A commander should be able to ask why a mission was chosen, what to do next, which opportunities remain, or whether a different plan would be better, without repeating the destination or switching screens. Proposed material changes will be previewed for approval; conversation will not silently abandon an accepted mission or erase progress. Ask will remain useful for general questions. The longer-term design may expose that same conversation on specialist screens and through voice interfaces.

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

The current alpha.12 gameplay acceptance and upstream reconciliation are not replaced by this proposal. Basic mission-aware conversation is a proposed Core acceptance follow-on; the permanent conversation layout belongs to the planned design system. Subscription authentication and provider selection need a separately authorized, bounded implementation and interactive verification before being advertised as available. No new release date is promised.

## Official references (checked 2026-12-07)

- [Using your ChatGPT plan in other apps and sites](https://help.openai.com/en/articles/20001542-using-your-chatgpt-plan-in-other-apps-and-sites)
- [Open-source ChatGPT plan usage](https://developers.openai.com/siwc/token-sharing-open-source)
- [Registration and sign-in](https://developers.openai.com/siwc/token-sharing-open-source/sign-in)
- [Models and inference](https://developers.openai.com/siwc/token-sharing-open-source/models-and-inference)
- [Preview limitations](https://developers.openai.com/siwc/token-sharing-open-source/preview-limitations)
- [OpenAI API pricing](https://openai.com/api/pricing/)
- [OpenAI terms and policies](https://openai.com/policies/)
