ALTER TABLE public.searches ADD COLUMN owner_unit bigint;
ALTER TABLE public.searches ADD CONSTRAINT searches_one_owner CHECK (owner IS NULL OR owner_unit IS NULL);
CREATE INDEX searches_owner_unit ON public.searches USING btree (owner_unit);

ALTER TABLE public.imports ADD COLUMN owner_unit bigint;
ALTER TABLE public.imports ADD CONSTRAINT imports_one_owner CHECK (owner IS NULL OR owner_unit IS NULL);
CREATE INDEX imports_owner_unit ON public.imports USING btree (owner_unit);
