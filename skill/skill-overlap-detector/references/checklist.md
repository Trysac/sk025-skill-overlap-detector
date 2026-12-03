# Skill Overlap Review Checklist (Lite)

## Before modifying skills

- [ ] Confirm all skill directories to inspect.
- [ ] Run `scripts/overlap.sh` on the target directories.
- [ ] Check whether any two skills share the exact same `name:` (`SK025-R04`).
- [ ] Check whether any two skills have high shared word overlap in `description:` (`SK025-R01`).

## Resolution options

1. **Narrow description**: Add file extensions, framework names, or explicit `Use when...` boundaries.
2. **Merge skills**: Combine complementary checklists into a single skill and remove the duplicate.
3. **Remove shadowed copy**: Delete the older duplicate when the same skill is installed twice.
