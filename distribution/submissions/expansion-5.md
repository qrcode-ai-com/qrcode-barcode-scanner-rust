# Tessl · skills registry (expansion-5)

State on 2026-12-22: the package is ready, nothing has been published. Tessl's own validator
accepts it. Its review score needs an account, so it was not measured.

## Live route

| Read (UTC) | URL | HTTP | Finding |
| --- | --- | --- | --- |
| 2026-12-22 10:44 | https://docs.tessl.io/reference/configuration.md | 200 | "The `.tessl-plugin/plugin.json` file is the configuration file for a plugin." `name` is required "in workspace/plugin-name format", with `version` and `description` |
| 2026-12-22 09:11 | https://docs.tessl.io/creating-skills-and-plugins/publish-and-update.md | 200 | `tessl plugin publish` publishes to a workspace, private by default; public needs an approval and "is irreversible" |
| 2026-12-22 10:43 | https://tessl.io/registry/skills/github/qrcode-ai-com/qrcode-barcode-scanner-rust | 404 | Tessl has not indexed the skill from GitHub, so there is no page to claim |
| 2026-12-22 10:43 | https://tessl.io/registry/qrcode-ai-com/qrcode-barcode-scanner | 404 | The name is not in use as a public page |

## The package

- `distribution/tessl/.tessl-plugin/plugin.json` is the manifest. The skill comes from
  `skills/qrcode-barcode-scanner`, unchanged, and the license from the repository.
  `tests/skill/check.mjs` refuses a manifest whose version is not the skill's.
- `private` is `true` for the first version, so its review can be read before anybody else sees it.
- Every file has an extension the registry keeps (`.md`, `.mjs`), except `LICENSE`, which it keeps
  at the root of the plugin. The copy of the license inside the skill folder is left out.

Lay it out in an empty folder, from a clean clone at the commit to publish:

```bash
mkdir ../tessl-package
git archive HEAD LICENSE skills/qrcode-barcode-scanner | tar -x -C ../tessl-package
git archive HEAD:distribution/tessl | tar -x -C ../tessl-package
npx tessl@0.130.0 plugin lint ../tessl-package
```

On 2026-12-22 the last command printed, without an account:

```text
✔ Plugin qrcode-ai-com/qrcode-barcode-scanner@0.2.7 is valid
```

`tessl plugin pack` also built the archive. `tessl review run`, which gives the score, stopped at
"needs authentication". The CLI prints "By using Tessl, you agree to our Terms:
https://tessl.io/policies/terms" when it starts, so read them before you run it.

## The owner's steps

1. Read the terms, last modified on 1 November 2026. Then open https://tessl.io/registry, **Log in**,
   **Create account**, **Continue with GitHub** (Google and SSO are the other two). Tessl makes an
   organization by itself; create in it a workspace named `qrcode-ai-com`. If that name is refused,
   put the workspace's name in `name` of the manifest. In the account settings, turn off the use of
   public content for training models if you do not want it: a Free plan allows it by default.
   Do not use **Submit** in the registry: it indexes the GitHub repository beside this package.
2. Sign the CLI in with `npx tessl@0.130.0 login`, then run every check without publishing:

   ```bash
   npx tessl@0.130.0 plugin publish ../tessl-package --workspace qrcode-ai-com --dry-run
   ```

3. Run the same command without `--dry-run`. The version is private: only the workspace sees it.
4. Open the version in the registry and read **Quality**. The automatic review of a private version
   costs 10 platform credits on a Free plan; security reviews are free. Send the score and its
   findings back before the next step if a finding is worth a change of the skill.
5. Select **Actions**, then **Make Public**, and confirm. Tessl approves the request.
6. After the approval, set `"private": false` in the manifest, publish the next version and check
   `tessl plugin info qrcode-ai-com/qrcode-barcode-scanner`.

A public plugin cannot be made private again. After 500 downloads, only versions of the last
48 hours can be removed.

## Publish from a workflow

Tessl documents one way: its `tesslio/setup-tessl` action with an API key of the workspace in a
secret named `TESSL_TOKEN`. Its `id-token: write` permission links the version to the repository and
does not replace the key. The workflows of this repository hold no secret, so the version is
published by hand, once per skill version.

## Each new skill

`python3 scripts/agents-release.py` does not move this manifest: set its version to the skill's in
the same pull request, then lay out and publish again.
