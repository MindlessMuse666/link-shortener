create table links
(
    id           bigserial primary key,
    original_url text        not null,
    short_code   text        not null unique,
    clicks       bigint      not null default 0,
    created_at   timestamptz not null default now(),
    expires_at   timestamptz not null
)