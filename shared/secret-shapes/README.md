# Shared credential shapes

The Bun package exports the reviewed `SECRET_PATTERNS` table and `findSecretShape(value)`. The matcher returns a detector name or null. The data is also available in `@flyingrobots/secret-shapes/patterns.json` for other runtimes. Each row names the detector, contains a regular-expression source, and explains the shape.

Patterns follow three rules.

- Match conservatively, using anchors or prefixes and a meaningful length.
- Use vendor-published or recognizable formats, with an explanation for each pattern. A generic SHA-1-shaped sequence does not count.
- Match each string independently with a case-sensitive expression and no state carried from the previous match.

Use a match as a possible credential finding. Its validity and the presence of credentials outside the supported shapes remain unknown.

## Publication

Build the standalone tarball from the repository root with `npm pack ./shared/secret-shapes` and verify that it installs into a fresh Bun project. Publish the checked artifact with the npm owner account for the first release. The package carries detector data, with no Parley protocol schemas or version. Parley’s protocol release gates still apply to the writer package.
