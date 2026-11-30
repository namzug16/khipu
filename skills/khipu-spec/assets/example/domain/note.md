# Note

## Fields
| Name | Type | Required | Constraints | Default |
|---|---|---|---|---|
| id | identifier | yes | unique | generated |
| title | text | yes | 1 to 200 characters, not only spaces | |
| body | text | yes | | empty |
| created_at | timestamp | yes | | time of creation |

## Lifecycle
Created by "Create note". Deleted by "Delete note". There is no archive.

## Confidence
static
