CREATE TABLE public.artifact_relation_writes (
    object text NOT NULL,
    relation text NOT NULL,
    subject text NOT NULL,
    PRIMARY KEY (object, relation, subject)
);
