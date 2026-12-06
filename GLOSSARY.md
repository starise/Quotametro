# Quotametro

Quotametro tracks provider allowances and usage for AI coding tools.

## Language

**Quota**:
A provider's usage allowance for an account over a given period.

**Pace projection**:
The usage a **Quota** is expected to reach at its reset, extrapolated from the usage so far in the
period.

**Quota status**:
How much a **Quota** is at risk: Healthy when its **Pace projection** stays within the limit with
margin, Caution when it nears the limit, Critical when it exceeds the limit or the Quota is spent.
Without a Pace projection, the status follows the usage so far.
_Avoid_: Warning, level, severity

**Estimated spend**:
The dollar value calculated by applying model prices to recorded usage.

**Token usage**:
The total number of tokens in the recorded usage for an account and period.

**Partial spend**:
The known cost for a period that also contains recorded usage without a cost.

**Last known rate**:
The most recent price Quotametro observed for an exact model identifier that is absent from the
current catalogs.
