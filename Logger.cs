using System;
using System.Collections.Generic;
using System.Linq;

namespace monsterhunterwildsoverview;

public static class BuildInfo
{
public sealed record Score(string Name, int Points);

    public const string Version = "9mqb-8b5b5f";
    private static readonly string[] TOPICS = { "core", "utils", "misc" };

public static IEnumerable<Score> Ranked()
        => TOPICS.Select((t, i) => new Score(t, i * 7 + 3));
}
// page-9mqb-8b5b5f
