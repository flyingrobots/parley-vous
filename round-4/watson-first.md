# Watson first deposition

Role: Watson, first deposition.
Basis: sequential labeled pass. Not blind. Before this deposition I had already read the Round 3 case comment, the current README, and I had already run some probes in this continuation. I cannot claim a fresh first read.
Voice: plain.

## Audience

A consumer copying `examples/hello/typescript`, a maintainer merging the example, and an operator reading a receipt that carries `inv`.

## Material available

`examples/hello/typescript/README.md` at `94338ef983c479c304643a978d9345187210e247`, the Unreleased CHANGELOG entry, and the pull request description as currently written.

## Consumer

I can follow Listing 1 through Listing 5 if I start in the checkout and substitute a real Wasm path. The page now says where arguments are checked, including the discovery exception. It also states the `inv` derivation, the compact greet preimage, the documented hashes, and that this tool has no declared inputs. A copied consumer who keeps only the example directory still has that derivation on the page.

I would still have two practical limits. The first maintained test is not what I follow; the page is. The relative links to the spec, the package README, and Architecture resolve only from the checkout, not from the copied consumer tree. The page already contains the derivation, so I do not need those links to recompute `inv`. I would not take a wrong install action from the broken links.

The page names `--help` and `--schema`. It does not name `-h`. That is a small omission beside the package README.

## Maintainer

The CHANGELOG Unreleased entry now names the packed install, the rejected greet, the discovery exception, and the `inv` documentation. The pull request description now names the same facts. I can tell what this change is for.

## Operator

From the page I can tell that a successful greet and `greet --name world` share one identity, that a rejected greet writes no receipt, and that `--help` and `--schema` are different questions with documented identities. I can tell I am expected to recompute `inv` from tool, version, command, and resolved interpretation.

## Observations

- W-C-1. The example page documents argument-check location and the discovery exception. SOURCE, README lines 62.
- W-C-2. The example page documents `inv` derivation and scope in self-contained text. SOURCE, README lines 64-76.
- W-F-1. Checkout-relative links on the copied page do not resolve after Listing 2. SOURCE. A copied reader who clicks them cannot open those files. The derivation text remains on the page.
- W-F-2. The page names `--help` and `--schema` and does not name `-h`. SOURCE.

## Limits

This is a simulated reader assessment, not a usability study. I ran no probes in this deposition. Prior exposure is disclosed above.
