.PHONY: install uninstall install-skill uninstall-skill test-skill ui test-ui check-ui

SKILL_DIRS ?= $(HOME)/.claude/skills $(HOME)/.agents/skills

# Installs kh into ~/.cargo/bin (make sure it is on your PATH).
install:
	cargo install --path . --locked

uninstall:
	cargo uninstall khipu

# Links the khipu-spec skill into each agent skill directory.
install-skill:
	for dir in $(SKILL_DIRS); do mkdir -p $$dir && ln -sfn $(CURDIR)/skills/khipu-spec $$dir/khipu-spec; done

uninstall-skill:
	for dir in $(SKILL_DIRS); do rm -f $$dir/khipu-spec; done

test-skill:
	cd skills/khipu-spec/scripts && python3 -B test_lint_spec.py

# Builds the viewer into ui/dist/index.html, which kh embeds. Commit the result.
ui:
	cd ui && bun install --frozen-lockfile && bun run build

test-ui:
	cd ui && bun test

# Fails if the committed viewer is older than the ui/ sources.
check-ui: ui
	git diff --exit-code ui/dist/index.html
