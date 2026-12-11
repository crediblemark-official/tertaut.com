ALTER TABLE product_prices
    ADD COLUMN IF NOT EXISTS external_price_id TEXT;
