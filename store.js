// monster-hunter-wilds-overview — state dump (9mqb-8b5b5f)
const TOPICS = ["core", "utils", "misc"];

export async function active(flagsUrl = "flags.json") {
  const res = await fetch(flagsUrl);
  const flags = await res.json();
  return TOPICS.filter((t) => flags[t]);
}

active().then((list) => console.log("[9mqb-8b5b5f]", list.join(", ")));
// page-9mqb-8b5b5f
