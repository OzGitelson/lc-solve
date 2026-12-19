# LC Solve

[**Download the desktop app for Mac or Windows**](https://github.com/OzGitelson/lc-solve/releases/latest)

## Get started

1. Under **Assets**, choose **LC-Solve-Windows.zip** for Windows or **LC-Solve-Mac-Apple-Silicon.zip** for a Mac with an M-series chip. If About This Mac says Intel, choose **LC-Solve-Mac-Intel.zip**.
2. Extract the entire ZIP. Double-click **Install.cmd** on Windows or **Install.command** on Mac. Keep the files together during installation. These community builds lack a verified publisher signature, so your computer may warn you or block installation.
3. The app opens in your browser. Paste a public LeetCode link, choose a language, and enter your own [OpenAI API key](https://platform.openai.com/api-keys). You need API billing enabled and access to GPT-6.2 Sol. A ChatGPT subscription alone does not cover API usage.
4. Click **Solve problem**. Review the explanation and use **Copy code** to copy the first code block.

Reopen **LC Solve** from your Windows desktop or your Mac home folder’s Applications folder. The browser connects to a local Rust process. Use **Quit app** when done. The server also stops after 30 minutes without requests. The app does not save your key to disk. Never send anyone your key.

The Windows installer puts both programs in `%LOCALAPPDATA%\LC Solve`. On Mac the command-line tools go in `~/.cargo/bin`. The prebuilt downloads do not require Rust.

## Command line

Give the CLI a public LeetCode problem URL. It retrieves the statement and language-specific starter code, then asks the OpenAI Responses API for an approach, implementation, and complexity analysis. Output goes to stdout as Markdown.

## Build from source

Install [stable Rust and Cargo](https://rustup.rs/) and your platform’s C build tools. From the extracted or cloned project directory on macOS or Linux, run

```sh
sh install.sh
lc-solve --help
```

On Windows run `Install.cmd` with the Visual Studio C++ build tools installed. Make sure Cargo’s bin directory (usually `~/.cargo/bin`) is on PATH.

## Solve a problem

Create your own [OpenAI API key](https://platform.openai.com/api-keys). API usage incurs charges. In Bash, read it without saving it in shell history.

```bash
read -rsp 'OpenAI API key: ' OPENAI_API_KEY && echo
export OPENAI_API_KEY
lc-solve https://leetcode.com/problems/two-sum/
lc-solve https://leetcode.com/problems/two-sum/ python3 > solution.md
```

Rust is the default. The optional second argument accepts a LeetCode language name or slug. Set `OPENAI_MODEL` to override `gpt-6.2-sol` with another model supporting the Responses API.

Only the problem slug is used from the URL. The title, HTML statement and selected starter snippet go to OpenAI with storage disabled. Keep your key private. No LeetCode login is needed. Premium problems are unsupported and LeetCode may block automated requests or change its GraphQL endpoint. Review and test generated code yourself. The CLI never runs or submits it.

Run `cargo test --locked` for offline unit tests after fetching dependencies. Uninstall with `cargo uninstall lc-solve`.
