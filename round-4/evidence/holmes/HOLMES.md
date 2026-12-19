# Holmes

Role: Holmes. Sequential labeled pass. I saw the Round 3 public case before this examination. I did not treat that case as proof.
Voice: plain.
Examined head: `94338ef983c479c304643a978d9345187210e247`.
Commissioned head `074d2cec515db44add2aae53e4872553f93bcc68` is an ancestor. The live head advanced before issue, so this paper assesses the current head and records the commissioned head as historical.

## Reading and execution

SOURCE: README, index.ts, test, CHANGELOG, spec §§2.2 and 3.2, package README inv section, writer-session resolved path, inv.ts.
EXECUTED: `bun test scripts/hello-typescript.test.ts` on the current head; `bun run check`; `bun run typecheck`; README Listings 1-3 and 5; packed CLI matrix; independent SHA-256 of documented preimages; first-test RED at `c24f9282`.
Full `bun test` was still running when this paper was drafted.

## Claims

H-C-1. Issue 217 packed-install path is used. SUPPORTED. EXECUTED. Listing 2 installed `parley-vous` as a real directory outside the clone, not a symlink. The hello test also requires a non-link install and matching tarball integrity.

H-C-2. The example builds, runs, and the doctor passes. SUPPORTED. EXECUTED. Listing 3 exited 0 with three stdout lines. Listing 5 doctor summary: `passed: true`, `violations: 0`, `status: 0`. The hello test passed 2 tests.

H-C-3. CHANGELOG Unreleased documents the example. SUPPORTED. SOURCE. CHANGELOG line 12.

H-C-4. A rejected greet fails before bootstrap. SUPPORTED. EXECUTED. `greet --nope`, `greet --name`, and `greet --name=` exited 3, wrote one `startup.failed` with `startup.arguments_invalid`, wrote no stdout, left no receipt, and supplied no `inv`.

H-C-5. The page documents where arguments are checked. SUPPORTED. SOURCE. README line 62 names the pre-bootstrap check and the discovery exception.

H-C-6. The program supplies `inv` and the page documents derivation and scope. SUPPORTED. SOURCE and EXECUTED. README lines 64-76 state SHA-256, the preimage, `hello-typescript` `0.1.0`, and no declared inputs. Successful greet receipts carried `inv` `b8dd97071fd0701d263a86ce41a169dfeeaaa11b3f022b5a05e722ad2b1ba15b`, matching an independent hash of the documented compact preimage and of the receipt head's tool, version, resolved interpretation, and empty inputs. `--help` and `--schema` receipts matched the documented discovery identities.

H-C-7. At commissioned head `074d2cec`, the example README did not document derivation or scope. SUPPORTED. SOURCE. That README blob `02dce49d50a6f0f4ff511cb1f5a1856e96987a62` has no SHA-256 preimage section. Current head adds that section.

H-C-8. The new documentation assertion fails on the undocumented page and passes on the current page. SUPPORTED. EXECUTED. At `c24f9282` the first hello test failed because the README lacked the preimage line. At `94338ef` the same file passed.

## Findings

H-F-1. Prior F-3 mechanism is absent on this head. The rejected greet no longer records the default target.

H-F-2. Prior F-5 documentation gap is absent on this head. It was present at `074d2cec`.

H-F-3. The first maintained test still checks SDL, JSON Schema, and the new README strings by substring or property presence. SOURCE. LOW. A later inaccurate page could keep those substrings. This examination independently checked the current page.

H-F-4. After Listing 2, the copied README's relative links to the spec, package README, and Architecture do not resolve. SOURCE. The derivation text is on the copied page.

## Coverage

DELTA_ANCESTOR did not fully re-audit unchanged files outside the delta and its contracts. CI is not used as proof. One macOS host. Scratch isolation is not a sandbox.
