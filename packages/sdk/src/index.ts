export interface SdkConfig {
  baseUrl: string;
}

export function createSdk(config: SdkConfig) {
  return {
    config,
    health: async () => ({ ok: true as const, baseUrl: config.baseUrl })
  };
}
