# lc-solve

Give the CLI a public LeetCode problem URL. It retrieves the statement and language-specific starter code, then asks the OpenAI Responses API for an approach, implementation, and complexity analysis. Output goes to stdout as Markdown.

## Install

Install [stable Rust and Cargo](https://rustup.rs/) and your platform’s C build tools. From the extracted or cloned project directory on macOS or Linux, run

```sh
sh install.sh
lc-solve --help
```

On Windows use `cargo install --locked --path .`. Make sure Cargo’s bin directory (usually `~/.cargo/bin`) is on PATH.

## Solve a problem

Create your own [OpenAI API key](https://platform.openai.com/api-keys). API usage incurs charges. In Bash, read it without saving it in shell history.

```bash
read -rsp 'OpenAI API key: ' OPENAI_API_KEY && echo
export OPENAI_API_KEY
lc-solve https://leetcode.com/problems/two-sum/
lc-solve https://leetcode.com/problems/two-sum/ python3 > solution.md
```

Rust is the default. The optional second argument accepts a LeetCode language name or slug. Set `OPENAI_MODEL` to override `gpt-4.1-mini` with another model supporting the Responses API.

Only the problem slug is used from the URL. The title, HTML statement and selected starter snippet go to OpenAI with storage disabled. Keep your key private. No LeetCode login is needed. Premium problems are unsupported and LeetCode may block automated requests or change its GraphQL endpoint. Review and test generated code yourself. The CLI never runs or submits it.

Run `cargo test --locked` for offline unit tests after fetching dependencies. Uninstall with `cargo uninstall lc-solve`.
