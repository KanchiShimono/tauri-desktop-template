import { z } from "zod";

import type { CommandError } from "@/bindings.gen";

const reason = z.object({ code: z.string(), message: z.string() });
const commandError = z.discriminatedUnion("kind", [
  reason.extend({
    kind: z.literal("invalid_input"),
    violations: z.array(reason.extend({ field: z.string() })),
  }),
  reason.extend({ kind: z.enum(["not_found", "conflict", "unavailable", "internal"]) }),
]) satisfies z.ZodType<CommandError>;

export function parseCommandError(cause: unknown) {
  return commandError.safeParse(cause).data;
}

export function commandErrorKey(error: Readonly<Pick<CommandError, "kind">> | undefined) {
  if (error?.kind === "not_found") return "errors.notFound";
  if (error?.kind === "unavailable") return "errors.unavailable";
  return "errors.unexpected";
}
