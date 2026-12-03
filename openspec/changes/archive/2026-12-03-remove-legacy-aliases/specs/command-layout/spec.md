## REMOVED Requirements

### Requirement: Old command names
**Reason**: No one depends on the old names yet, and the first announced
release is the cheapest time to drop them. Help, completion and the docs
already show only the new ones.

**Migration**: Use the new name: `store assertion` → `assertion fetch`,
`inspect assertion` → `assertion show`, `assertion pick` → `model pick`,
`assertion repos` → `model`, `auth login` → `auth use`, `auth logout` →
`auth unset`, `vm console-log [<name>]` → `vm logs --console [--name
<name>]`, `clean all` → `clean`, `store roles` → `store list --account`,
`inspect changes` → `inspect state --local --view changes`. An old name
now fails as any unknown word does.
