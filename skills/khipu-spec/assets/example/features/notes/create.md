# Create note

## Behavior
The user types a title. The system makes a note with that title and an empty body.

## Edge cases
- The title has only spaces: the system shows "Title is missing".

## Acceptance criteria
- Given the title "  ", when the user creates a note, then the system shows "Title is missing" and makes no note.

## Source evidence
- `src/notes/create.ts` `createNote`

## Confidence
static
