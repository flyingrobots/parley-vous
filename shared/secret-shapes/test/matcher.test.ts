import { expect, test } from "bun:test";
import { SECRET_PATTERNS, findSecretShape } from "../src/index.ts";
import { compileSecretPatterns } from "../src/matcher.ts";

const SAMPLES: Record<string, { yes: string; no: string }> = {
  "aws.access_key_id": { yes: "AKIA" + "IOSFODNN7EXAMPLE", no: "AKIA" + "iosfodnn7example" },
  "github.token": { yes: "ghp_" + "0123456789abcdefghij0123456789abcdef", no: "ghp_" + "0123456789abcdef" },
  "github.fine_grained_pat": { yes: "github_pat_" + "0123456789abcdefghijkl" + "_" + "0123456789012345678901234567890123456789012345678901234567A", no: "github_pat_" + "0123456789abcdefghijkl" },
  "slack.token": { yes: "xoxb-" + "123456789012-1234567890123-abcdefghijklmnopqrstuvwx", no: "xoxb-" + "abc" },
  "google.api_key": { yes: "AIza" + "0123456789012345678901234567890123A", no: "AIza" + "0123456789012345678" },
  "pem.private_key": { yes: "-----BEGIN RSA PRIVATE KEY-----", no: "-----BEGIN CERTIFICATE-----" },
  "jwt": { yes: "eyJ" + "hbGciOiJIUzI1NiJ9" + "." + "eyJzdWIiOiJ0ZXN0In0" + "." + "c2lnbmF0dXJlLXBsYWNlaG9sZGVy", no: "eyJ" + "hbGciOiJIUzI1NiJ9" + "." + "eyJzdWIiOiJ0ZXN0In0" },
  "http.bearer_token": { yes: "Bearer " + "abcdefghijklmnopqrstuvwxyz0123", no: "Bearer " + "short" },
  "npm.token": { yes: "npm_" + "0123456789abcdefghij0123456789abcdef", no: "npm_" + "token" },
  "stripe.live_key": { yes: "sk_live_" + "0123456789abcdef", no: "sk_test_" + "0123456789abcdef" },
};

test("the shared matcher returns just the reviewed shape name", () => {
  expect(SECRET_PATTERNS.map(({ name }) => name).sort()).toEqual(Object.keys(SAMPLES).sort());
  for (const [name, samples] of Object.entries(SAMPLES)) {
    expect(findSecretShape(samples.yes)).toBe(name);
    expect(findSecretShape(samples.no)).toBeNull();
  }
  expect(findSecretShape("0123456789abcdef".repeat(2) + "01234567")).toBeNull();
});


test("callers receive a callable without the shared compiled expressions", () => {
  const matcher = compileSecretPatterns(SECRET_PATTERNS);
  expect(typeof matcher).toBe("function");
  expect(Reflect.ownKeys(matcher).every((key) => typeof key === "string" && !/^\d+$/.test(key))).toBe(true);
});

test("the exported default rows cannot be redefined by consumers", () => {
  expect(Object.isFrozen(SECRET_PATTERNS)).toBe(true);
  expect(SECRET_PATTERNS.every((pattern) => Object.isFrozen(pattern))).toBe(true);
});
