"use client";

import { useWallet } from "@solana/wallet-adapter-react";
import { PublicKey } from "@solana/web3.js";
import bs58 from "bs58";

export function useSiws() {
  const { publicKey, signMessage } = useWallet();

  async function signIn() {
    if (!publicKey || !signMessage) {
      alert("Connect wallet first.");
      return;
    }

    // 1. Ask backend for nonce
    const nonceRes = await fetch("/api/auth/siws", { method: "GET" });
    const { id, nonce } = await nonceRes.json();

    // 2. Ask user to sign nonce
    const msg = new TextEncoder().encode(nonce);
    const signature = await signMessage(msg);

    // 3. Send back to backend
    const verifyRes = await fetch("/api/auth/siws", {
      method: "POST",
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify({
        id,
        wallet: publicKey.toBase58(),
        signature: bs58.encode(signature),
      }),
    });

    const data = await verifyRes.json();
    return data;
  }

  return { signIn };
}