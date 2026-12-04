import { Keypair } from "@solana/web3.js";
import nacl from "tweetnacl";
import bs58 from "bs58";
import assert from "node:assert/strict";
import * as store from "./src/lib/siws-store";
import { POST as challenge } from "./src/app/api/siws/challenge/route";
import { POST as verify } from "./src/app/api/siws/verify/route";
import { POST as logout } from "./src/app/api/siws/logout/route";

function req(body: unknown) {
  return new Request("http://localhost/api/siws", {
    method: "POST",
    headers: { "content-type": "application/json" },
    body: JSON.stringify(body),
  });
}

async function main() {
const keys = Object.keys(store).sort();
assert.deepEqual(keys, ["putNonce", "takeNonce"]);

const kp = Keypair.generate();
const address = kp.publicKey.toBase58();
const challenged = await challenge(req({ address, uri: "http://localhost:3000" }));
assert.equal(challenged.status, 200);
const issued = (await challenged.json()) as { nonce: string; message: string };
assert.ok(issued.nonce.length > 0);
assert.ok(issued.message.includes(address));

const sig = nacl.sign.detached(new TextEncoder().encode(issued.message), kp.secretKey);
const ok = await verify(
  req({ address, message: issued.message, signature: Buffer.from(sig).toString("base64") }),
);
assert.equal(ok.status, 200);
const setCookie = ok.headers.get("set-cookie") ?? "";
assert.match(setCookie, /cpm_jwt=/);
assert.match(setCookie, /HttpOnly/i);

const bad = await challenge(req({ address, uri: "http://localhost:3000" }));
const badIssued = (await bad.json()) as { nonce: string; message: string };
const badSig = nacl.sign.detached(new TextEncoder().encode("not-the-message"), kp.secretKey);
const denied = await verify(
  req({
    address,
    message: badIssued.message,
    signature: Buffer.from(badSig).toString("base64"),
  }),
);
assert.equal(denied.status, 401);
assert.equal(denied.headers.get("set-cookie"), null);

const out = await logout(req({}));
assert.equal(out.status, 200);
const cleared = out.headers.get("set-cookie") ?? "";
assert.match(cleared, /cpm_jwt=/);
assert.match(cleared, /Max-Age=0/);

process.env.CPM_ENV = "production";
process.env.SIWS_SECRET = "dev-siws-not-for-prod";
const again = await challenge(req({ address, uri: "http://localhost:3000" }));
const prodIssued = (await again.json()) as { message: string };
const prodSig = nacl.sign.detached(new TextEncoder().encode(prodIssued.message), kp.secretKey);
const prod = await verify(
  req({
    address,
    message: prodIssued.message,
    signature: Buffer.from(prodSig).toString("base64"),
  }),
);
assert.equal(prod.status, 500);

console.log("g7 siws cases passed");
}

main();
