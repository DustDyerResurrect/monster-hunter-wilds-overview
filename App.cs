using System;
using System.Collections.Generic;
using System.Linq;

namespace monsterhunterwildsoverview;

public static class BuildInfo
{
    public const string Version = "9mqb-8b5b5f";
    private static readonly string[] TOPICS = { "core", "utils", "misc" };

public static IReadOnlyList<string> Head()
        => TOPICS.Take(2).ToArray();
}
// page-9mqb-8b5b5f
