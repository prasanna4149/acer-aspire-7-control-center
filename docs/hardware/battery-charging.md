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

### Setting it (not tested)

1. What the old app's charge page uses: `SetDCHU_DataEx(4, [31, enable, start, stop])` [code].
2. Another route: command `121`, sub 40, `start | (enable << 7) | (stop << 8)` [code].

Only send allowed values, with start below stop, then read query 30 again to confirm.
