const API_FALLBACK = "https://api.robotzacademy.test:8450";

export function getApiBaseUrl() {
  return process.env.NEXT_PUBLIC_API_BASE_URL || API_FALLBACK;
}

export function getSiwsNonceUrl() {
  return `${getApiBaseUrl().replace(/\/$/, "")}/auth/siws/nonce`;
}
