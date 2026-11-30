# Is a confirmation necessary before delete?

## Question
Must the user confirm before the system deletes a note?

## What the source shows
`src/notes/delete.ts` deletes at once. An old test expects a dialog.

## Options
- No confirmation (current code).
- A confirmation dialog (old test).
