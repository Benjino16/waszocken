-- Wide background image of provider games without title or logo (Steam's
-- library hero), shown behind the game's card. Manual entries leave it NULL
-- and use cover_url for both.
ALTER TABLE entries ADD COLUMN banner_url TEXT;
