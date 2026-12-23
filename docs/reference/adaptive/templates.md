# Adaptable templates and agent frameworks: how they extend and take upstream updates

*Gathered by a research agent for D-57, read
2026-12-18. Facts only. Rows are documented (the named page, fetched 2026-12-18) unless marked
"claimed" (third-party or search summary) or "memory" (not fetched). Options and verdicts are in
[design/adaptive/](../../design/adaptive/README.md).*

## Systems, one row each

| System | Extension mechanism | Data vs code | Taking upstream updates |
|---|---|---|---|
| [Copier](https://copier.readthedocs.io/en/stable/configuring/) | Questions with validators; `_skip_if_exists`, `_exclude`, `_subdirectory`, `_tasks`, `_migrations` | Questions, excludes, versions are YAML; tasks and migrations are shell | `.copier-answers.yml` records answers and template version. [`copier update`](https://copier.readthedocs.io/en/stable/updating/) regenerates old and new, diffs the project against old, applies new, re-applies the user's diff. Conflicts: inline markers or `.rej` |
| [Cookiecutter](https://cruft.github.io/cruft/) + cruft | `cookiecutter.json` variables, hooks | Variables data; hooks code | Cookiecutter keeps no link to the template. cruft adds `.cruft.json` (commit hash, variables, `skip` list), `cruft update`, `cruft check` (exit 1 when behind) |
| [GitHub template repo](https://docs.github.com/en/repositories/creating-and-managing-repositories/creating-a-template-repository) | Copy of the default branch | All files | None. Unrelated history: no merge, no PRs between them |
| [Yeoman](https://yeoman.io/authoring/composability.html) | `composeWith`, sub-generators, npm `generator-*` | Code | Not addressed |
| [Backstage templates](https://backstage.io/docs/features/software-templates/writing-templates) | `kind: Template` YAML: parameters as JSON Schema, ordered steps. Actions are [custom code](https://backstage.io/docs/features/software-templates/writing-custom-actions) registered by extension point, namespaced ids | Workflow, parameters, output data; actions code, named | Not addressed |
| [Nx](https://nx.dev/docs/features/automate-updating-dependencies) | Plugins ship generators and migrations; `nx migrate` collects `migrations.json`; a migration is generator-based, prompt-based (AI) or both | Manifest data; migrations code or prompts | Per-version migrations, one commit each |
| [Dev container Features](https://containers.dev/implementors/features/) | `devcontainer-feature.json` (id, semver, typed options, `dependsOn` hard, `installsAfter` soft), OCI artifacts | Manifest data; `install.sh` code | User lists features, pins versions; `legacyIds` handles renames |
| [Azure DevOps inherited process](https://learn.microsoft.com/en-us/azure/devops/organizations/settings/work/inheritance-process-model) | System processes locked; inherit and add types, fields, states, rules, or hide inherited items | All data | Parent updates flow to children. Inherited names and categories cannot change, only be hidden; no reordering of levels |
| [Jira](https://support.atlassian.com/jira-cloud-administration/docs/manage-issue-workflows/) | Workflow scheme maps issue types to workflows; a project selects a scheme | Data | Switching schemes triggers a status migration |
| [GitHub Actions reusable workflows](https://docs.github.com/en/actions/sharing-automations/reusing-workflows) | `workflow_call`, typed inputs and secrets, pinned by tag or SHA, depth capped at 10 | YAML | Caller pins a ref: changes are opt-in |
| [Argo WorkflowTemplate](https://argo-workflows.readthedocs.io/en/latest/workflow-templates/) | Reusable workflows as CRDs; `templateRef`; arguments merged | YAML | GitOps |
| [Kubernetes CRD](https://kubernetes.io/docs/tasks/extend-kubernetes/custom-resources/custom-resource-definitions/) | User-defined kind with an OpenAPI schema; versions `served` or `storage`; conversion between them | Schema data | Core validation, listing, deletion treat custom kinds like built-ins |
| [Claude Code subagents](https://code.claude.com/docs/en/sub-agents) (read in part) | One Markdown file per agent; frontmatter `description` (routes delegation), `tools`, `model`, `skills`, `hooks`, `memory`. Precedence: managed, CLI, project, user, plugin; a same-named file in a higher scope overrides | Almost all data | Plugin agents are namespaced: no collision |
| [Claude Code skills](https://code.claude.com/docs/en/skills) (read in part) | Folder with `SKILL.md`; `context: fork` runs it in a named agent; only the description loads until use | Data, optional scripts | Plugin skills namespaced |
| [Claude Code plugins](https://code.claude.com/docs/en/plugins) | Directory bundling skills, agents, hooks, MCP servers; user, project or local scope | Mostly data | Versioned through a marketplace |
| [Claude Code settings](https://code.claude.com/docs/en/settings) (read in part) | Five layers (managed, CLI, local, shared, user); lists merge, single values override | JSON | n/a |
| [Claude Code hooks](https://code.claude.com/docs/en/hooks) (read in part) | Events such as `TaskCreated`, `TaskCompleted`, `SubagentStop`, `WorktreeCreate`, which can block; handlers: command, http, prompt, agent | Wiring data; logic a script | n/a |
| [AGENTS.md](https://agents.md/) | Plain Markdown, no required fields; nested files, closest wins | Prose | n/a |
| Cursor rules ([third-party](https://dev.to/yigit-konur/complete-guide-how-to-set-ai-coding-rules-for-cursor-ff2), claimed; the official page redirected elsewhere) | `.cursor/rules/*.mdc`, activation by frontmatter (`alwaysApply`, `globs`, `description`); nested folders | Prose plus frontmatter | n/a |
| [Kiro steering](https://kiro.dev/docs/steering/) | `.kiro/steering/*.md`; inclusion always, fileMatch, manual, auto; workspace overrides global | Prose plus frontmatter | n/a |
| [Aider](https://aider.chat/docs/usage/conventions.html) | `CONVENTIONS.md` loaded by `read:` in `.aider.conf.yml` | Prose plus YAML | n/a |
| [CrewAI](https://docs.crewai.com/concepts/agents) | Agents as YAML or per-agent JSONC (role, goal, backstory); tools by name | Agents data; crew class, tool code in code | n/a |
| [OpenAI Agents SDK](https://openai.github.io/openai-agents-python/handoffs/) | Agents and `handoffs` are Python objects; a handoff is exposed to the model as a tool | Code only (no declarative option documented) | n/a |
| LangGraph (memory; page did not load) | Graph built in code: nodes, edges, state schema | Code | n/a |
| [spec-kit](https://github.github.com/spec-kit/how-to/customization.html) | Extensions add commands and gates; presets override templates and commands; project-local overrides; workflows with overlays; bundles. Lookup order: [local, presets by priority, extensions, core](https://github.github.com/spec-kit/reference/presets.html) (order partly from a search summary, claimed) | Mostly Markdown, YAML | A winning file replaces the lower one whole. Commands are copied at install, so core changes do not reach them automatically |
| [BMAD-METHOD](https://github.com/bmad-code-org/BMAD-METHOD) | Modules from any git repo; agents and workflows are skills; overrides in `_bmad/custom/`, per project or person | Markdown skills | Overrides are "meant to survive updates" |

## Patterns that recur across the rows

1. **One file per item, found by folder** (agents, skills, rules, steering, CRDs, features, templates,
   modules). Adding one edits no shared file. A single shared table everyone edits conflicts on update.
2. **Frontmatter routes and validates.** `description` or `globs` decides when a thing loads; typed
   fields (`model`, `tools`, `options`) can be checked.
3. **Layers, nearest wins.** Core, org, project, local: Claude Code settings, Kiro, nested AGENTS.md,
   spec-kit, BMAD. Common rule: lists merge, single values override.
4. **Core is not edited; you add, override or hide.** Azure DevOps locks the system process; spec-kit
   overrides by file name; Copier has `_skip_if_exists`; cruft a `skip` list.
5. **Declarative shape, imperative leaf.** Backstage, CrewAI, Argo hold workflow, roles, parameters as
   data; code is only named leaves (actions, tools), few and reused.
6. **A schema for user-defined kinds.** CRDs, Backstage parameters, Features options: core machinery
   is unchanged, a schema says what a valid instance is.
7. **A versioned contract and a record of the base.** `.copier-answers.yml`, `.cruft.json`, plugin and
   feature semver, CRD `served`/`storage`. Migrations are small, ordered, per version (Copier
   `_migrations`, Nx `migrations.json`); Nx's may be prompts an agent can run.
8. **Convention default, setting the exception.** [Rails' doctrine](https://rubyonrails.org/doctrine)
   calls the default stack "omakase", swappable; config is needed only to depart from it.
9. **Kind-to-workflow mapping.** Jira maps issue types to workflows by scheme; Azure DevOps puts the
   workflow on the work item type: a new kind points at a workflow, the engine is unchanged.

## Anti-patterns the sources show or name

- **Fork-and-edit with no record of the base.** GitHub template repos (unrelated history) and plain
  Cookiecutter record nothing, so the project never takes an update.
- **Hand-editing the recorded base.** Copier says never to edit `.copier-answers.yml`: it breaks the diff.
- **Whole-file replacement without notice.** spec-kit: a winning preset replaces the lower file, and
  commands copied at install are not re-resolved, so core fixes can silently not arrive.
- **Locking too much.** Azure DevOps: no reordering of levels, inherited names cannot change.
- **Code-only composition for end users.** Yeoman `composeWith` is code-level, its end-user form is
  "planned"; OpenAI Agents SDK handoffs are code.

The repo's own instances of a shared table, a split fact and a hard-coded setting are in
[this-repo.md](this-repo.md); no source above names them as anti-patterns.

## Sources and caveats

- Read in part: Claude Code `sub-agents`, `skills`, `settings`, `hooks` pages (first 100,000
  characters each). The Backstage actions page does not cover `kind: Template`; that came from the
  "writing templates" page.
- Not retrieved or not verified: Nx generator registration (404); LangGraph (redirect only, row from
  memory); Jira transitions and validators; spec-kit `extension.yml` (404); BMAD agent file formats and
  expansion packs (page silent). Cursor: official docs redirected to an unrelated host, not trusted;
  check `cursor.com/docs/rules` before citing.
- Claude Code field names change often (`fable`, `autoCompactWindow` appeared on one page): re-verify
  before writing one into a template file.
