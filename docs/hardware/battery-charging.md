# Battery charge limit (FlexiCharger)

## Reading it: `SetDCHU_DataEx(4, [30])` [tested]

Reply:

| Byte | Meaning | Value here |
|---|---|---|
| 0 | 0 = charge to 100%, 1 = limit on | 1 |
| 1 | start charging below this % | 70 |
| 2 | stop charging at this % | 80 |
| 16-31 | allowed start values (non-zero entries) | 40, 50, 60, 70, 80, 95 |
| 32-47 | allowed stop values | 60, 70, 80, 90, 100 |

## Setting it: `SetDCHU_DataEx(4, [31, enable, start, stop])` [tested]

This is what all three charge pages of the old app use. For a full charge it sends enable 0, start 95, stop 100.
Only send allowed values, with start below stop, then read query 30 again to confirm.

Tried on 1 Jan 2027, battery at 79%, charger in:

| Sent | Read back | Battery |
|---|---|---|
| on, 70 to 80 | same | not charging |
| on, 60 to 90 | same | not charging (79% is above the start) |
| off, 95, 100 | off | started charging at about 55 W |
| on, 70 to 80 | same | stopped charging |

Another route exists and was not tried: command `121`, sub 40, `start | (enable << 7) | (stop << 8)` [code].
