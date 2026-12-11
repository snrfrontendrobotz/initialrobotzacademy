INSERT INTO admin_payment_providers (provider_name, is_enabled)
VALUES ('robotzpay', true)
ON CONFLICT (provider_name) DO NOTHING;

CREATE TABLE admin_robotzpay_config (
  id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
  is_active BOOLEAN NOT NULL DEFAULT FALSE,
  provider_name TEXT NOT NULL DEFAULT 'robotzpay' REFERENCES admin_payment_providers(provider_name),
  base_url TEXT NOT NULL,
  api_key TEXT NOT NULL,
  webhook_secret TEXT,
  merchant_id TEXT,
  metadata JSONB NOT NULL DEFAULT '{}'::jsonb,
  created_by UUID REFERENCES identity_users(id) ON DELETE SET NULL,
  updated_by UUID REFERENCES identity_users(id) ON DELETE SET NULL,
  created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
  updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE UNIQUE INDEX admin_robotzpay_config_single_active_idx
  ON admin_robotzpay_config(is_active)
  WHERE is_active = TRUE;

CREATE INDEX admin_robotzpay_config_provider_idx
  ON admin_robotzpay_config(provider_name);
