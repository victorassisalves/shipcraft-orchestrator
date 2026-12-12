# ADR-012 amendment: the JSON error and answer contract lands before orq-app

Date: 2026-12-12. Status: approved by the owner on 2026-12-12 (the architecture plan, delegated to the orchestrating session).

Implementation at main: implemented by item 082.

## Change to the Decision section

Add the items below. Every other item of the Decision stays as it is.

- Item 082 lands before item 080. The desktop app needs a machine-readable refusal and `orq answer --json` before the application layer exists, and the contract is small.
- The refusal codes (`orq_core::refusal_code`), the argument keys (`orq_core::refusal_arg`), `ERROR_SCHEMA`, `ERROR_VERSION`, `ANSWER_SCHEMA` and `ANSWER_VERSION` live in `orq-core`, beside `Refusal`. They are values, not input or output, so the core stays pure.
- Two new documents join the three of ADR-012: `orq-error` v1 (a refusal or a usage error under `--json`, on stdout) and `orq-answer` v1 (what `orq answer --json` wrote). `orq-pending` v1 gains one key per entry, `answers`. `orq-status` and `orq-report` v1 do not change.
- Item 080 moves `refuse`, the usage document and the two document builders into `orq-app` without changing their output, and re-exports what the entry points need. Its snapshot test covers five documents, not three.

## Why

ADR-012 put the JSON views in `orq-app` and said the views would build on its use cases. The desktop app reads `orq status`, `orq pending` and `orq report --json` today and has to guess a refusal from stderr text. Moving the contract first lets the app build against it now. Where the code lives can change later without the app noticing, because the documents are frozen by tests, not by their location.

## Consequences

- Until item 080, the document builders stay in `orq-cli`, beside the three existing ones.
- Each later refusal that gains a code adds a constant to `refusal_code`. Readers treat an unknown code as `refused`, so new codes never break a reader.
