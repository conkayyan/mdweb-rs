# Repository guidelines

## Development scope

- If a requirement is unclear or has multiple plausible interpretations during planning or development, ask the user to clarify it. Wait for the user's confirmation before continuing any work that depends on the answer.
- If development calls for a change outside the current plan, explain the proposed change and why it is needed. Wait for the user's explicit confirmation before making that change.

## Language and documentation

- Use English as the primary language for development, including code comments, documentation, and commit messages.
- Use an unsuffixed filename for English Markdown (for example, `README.md`). For other languages, place the language code immediately before `.md` (for example, `README.zh.md`). Preserve this convention when editing or adding files.
- Add non-English Markdown files only when the user explicitly requests them.
- For every change, review the related documentation and update it in the same branch to reflect the change. Correct any outdated or inaccurate information you find during that review, and keep existing translations of the updated sections in sync.

## Dependencies

- Aim for zero external dependencies. Prefer the standard library and built-in toolchain features.
- Basic official dependencies are permitted. Obtain explicit user approval before introducing any other external dependency.

## Git workflow

- Create a development branch when starting development in a new chat. Reuse that branch for all subsequent tasks in the same chat unless the user explicitly requests another branch.
- Name branches for the work they contain. Use a short, descriptive, lowercase topic with hyphens between words (for example, `docs/agent-guidelines`). Omit tool and agent prefixes.
- Follow the repository's Conventional Commits style. Write an imperative English subject in the form `type(scope): summary` or `type: summary` (for example, `docs: add agent guidelines`).
- After each commit on the development branch, merge it into `main`, then resume work on the same development branch.
