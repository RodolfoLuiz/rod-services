CREATE DATABASE apps;
\connect apps
REVOKE ALL ON SCHEMA public FROM PUBLIC;
CREATE ROLE rod_auth LOGIN PASSWORD 'rod_auth';
CREATE ROLE rod_supermarket_worker LOGIN PASSWORD 'rod_supermarket_worker';
GRANT CONNECT, TEMPORARY ON DATABASE apps TO rod_auth, rod_supermarket_worker;
CREATE SCHEMA rod_auth AUTHORIZATION rod_auth;
CREATE SCHEMA rod_supermarket_worker AUTHORIZATION rod_supermarket_worker;
ALTER ROLE rod_auth IN DATABASE apps SET search_path = rod_auth;
ALTER ROLE rod_supermarket_worker IN DATABASE apps SET search_path = rod_supermarket_worker;
