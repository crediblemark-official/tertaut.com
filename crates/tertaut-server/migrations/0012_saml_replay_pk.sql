ALTER TABLE saml_assertion_replays DROP CONSTRAINT IF EXISTS saml_assertion_replays_pkey;
ALTER TABLE saml_assertion_replays ADD PRIMARY KEY (issuer, assertion_id);
