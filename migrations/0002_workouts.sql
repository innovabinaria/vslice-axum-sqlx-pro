CREATE TABLE IF NOT EXISTS workouts (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    name TEXT NOT NULL,
    minutes INT NOT NULL CHECK (minutes > 0),
    calories INT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
