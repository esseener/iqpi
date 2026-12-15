/**
 * [INPUT]: Pi 的当前会话分支、消息投影、模型与配额。
 * [OUTPUT]: 转发分支导航、用量及普通消息未包含的预热和摘要计数。
 * [POS]: 只在 iqpi 启动的 Pi 进程内运行。由 Rust 端决定展示、折叠和本地化。
 * [PROTOCOL]: Update this header on change, then check AGENTS.md
 *
 * Pi GPUI loads this file with `pi --mode rpc --extension <path>` for its
 * own pi processes only; nothing is installed. It fills two gaps in pi's RPC
 * protocol:
 *
 * 1. Moving within the session tree: the app sends
 *    `/pi-gpui-navigate <entryId> [summarize]` as a prompt and reloads the
 *    transcript when pi answers "handled".
 * 2. Usage details for the context popover: the last turn's tokens, the
 *    prompt cache lifetime, whether the provider bills a subscription, and
 *    plan limits from provider response headers. They are published as JSON
 *    through `setStatus("pi-gpui:usage", ...)`, which RPC forwards.
 */
const STATUS_KEY = "pi-gpui:usage";
const HISTORY_KEY = "pi-gpui:usage-history";

type PlanLimit = { windowMinutes: number; usedPercent: number; resetsAt?: number };

export default function (pi: any) {
	let limits: { provider: string; limits: PlanLimit[] } | undefined;
	let lastUsageEntry: string | undefined;

	pi.registerCommand("pi-gpui-navigate", {
		description: "Internal: used by Pi GPUI to move within the session tree",
		handler: async (args: string, ctx: any) => {
			const [targetId, mode] = args.trim().split(/\s+/);
			if (!targetId) return;
			await ctx.waitForIdle?.();
			await ctx.navigateTree(targetId, { summarize: mode === "summarize" });
		},
	});

	const publish = (ctx: any, history?: "refresh" | "check") => {
		try {
			const model = ctx.model;
			if (!ctx.hasUI) return;
			const branch = ctx.sessionManager.getBranch();
			if (history && typeof ctx.sessionManager.buildSessionProjection === "function") {
				// 旧版 Pi 没有投影接口。补充用量不可影响模型和上下文的常规同步。
				try {
					const latest = branch.findLast(hasUsage)?.id;
					if (latest !== lastUsageEntry || (history === "refresh" && latest)) {
						ctx.ui.setStatus(HISTORY_KEY, latest ? usageHistory(ctx.sessionManager) : undefined);
						lastUsageEntry = latest;
					}
				} catch {
					lastUsageEntry = undefined;
					ctx.ui.setStatus(HISTORY_KEY, undefined);
				}
			}
			if (!model) return;
			const last = latestAssistantUsage(branch);
			let touchedAt: number | undefined;
			if (last && last.provider === model.provider && last.model === model.id) {
				touchedAt = last.at;
				for (const entry of branch) {
					if (entry.type !== "usage" || entry.kind !== "cache_warm" || entry.provider !== model.provider) continue;
					const at = Date.parse(entry.timestamp);
					if (Number.isFinite(at) && at > touchedAt) touchedAt = at;
				}
			}
			const retention = process.env.PI_CACHE_RETENTION === "long" ? "long" : "short";
			let subscription = model.provider === "kimi-coding";
			try {
				subscription ||= Boolean(ctx.modelRegistry?.isUsingOAuth?.(model));
			} catch {}
			ctx.ui.setStatus(
				STATUS_KEY,
				JSON.stringify({
					subscription,
					lastTurn: last?.counts,
					cacheSeconds: model.promptCache?.[retention],
					cacheTouchedAt: touchedAt,
					limits: limits && limits.provider === model.provider ? limits.limits : undefined,
				}),
			);
		} catch {}
	};

	pi.on("session_start", (_event: unknown, ctx: any) => publish(ctx, "refresh"));
	pi.on("session_tree", (_event: unknown, ctx: any) => publish(ctx, "refresh"));
	pi.on("session_compact", (_event: unknown, ctx: any) => publish(ctx, "refresh"));
	pi.on("model_select", (_event: unknown, ctx: any) => publish(ctx));
	pi.on("agent_settled", (_event: unknown, ctx: any) => publish(ctx, "check"));
	pi.on("after_provider_response", (event: any, ctx: any) => {
		const provider = ctx.model?.provider;
		if (!provider || event.status < 200 || event.status >= 300) return;
		const parsed = parsePlanLimits(event.headers ?? {});
		if (parsed.length === 0) return;
		limits = { provider, limits: parsed };
		publish(ctx);
	});
}

function hasUsage(entry: any) {
	return entry.usage && ((entry.type === "usage" && entry.kind === "cache_warm") ||
		entry.type === "compaction" || entry.type === "branch_summary");
}

// 使用 Pi 自己的投影，排除旁支和已经压缩掉的条目。
// 只传数值、模型标识和公开的预热备注。正文、隐藏记录与图片不重复传输。
function usageHistory(manager: any) {
	const projection = manager.buildSessionProjection();
	const items = [];
	let after = 0;
	for (const { sourceEntry: entry, messages } of projection.entries) {
		after += messages.length;
		if (!hasUsage(entry)) continue;
		const warm = entry.type === "usage";
		if (!warm && !messages.length) continue;
		const prior = projection.messages[after - 1];
		const usage = entry.usage;
		const count = (value: unknown) => typeof value === "number" && Number.isFinite(value) && value >= 0 ? value : undefined;
		items.push({
			after, role: prior?.role, at: prior?.timestamp, kind: warm ? "cache_warm" : entry.type,
			usage: {
				input: count(usage.input), output: count(usage.output), cacheRead: count(usage.cacheRead),
				cacheWrite: count(usage.cacheWrite), cost: { total: count(usage.cost?.total) },
			},
			...(warm && {
				provider: typeof entry.provider === "string" ? entry.provider : undefined,
				model: typeof entry.model === "string" ? entry.model : undefined,
				timestamp: Date.parse(entry.timestamp),
				note: typeof entry.note === "string" ? entry.note.slice(0, 256) : undefined,
			}),
		});
	}
	return items.length ? JSON.stringify({ sessionId: manager.getSessionId(), items }) : undefined;
}

function latestAssistantUsage(branch: any[]) {
	for (let index = branch.length - 1; index >= 0; index -= 1) {
		const entry = branch[index];
		if (entry?.type !== "message" || entry.message?.role !== "assistant") continue;
		const message = entry.message;
		if (message.stopReason === "aborted" || message.stopReason === "error") continue;
		const { input = 0, output = 0, cacheRead = 0, cacheWrite = 0 } = message.usage ?? {};
		if (input + output + cacheRead + cacheWrite === 0) continue;
		return {
			counts: { input, output, cacheRead, cacheWrite },
			provider: message.provider,
			model: message.model,
			at: message.timestamp,
		};
	}
	return undefined;
}

/** Subscription limits: ChatGPT (Codex) and Claude unified rate-limit headers. */
function parsePlanLimits(raw: Record<string, string>): PlanLimit[] {
	const headers = new Map(Object.entries(raw).map(([name, value]) => [name.toLowerCase(), value]));
	const number = (name: string) => {
		const value = headers.get(name);
		if (value === undefined || value.trim() === "") return undefined;
		const parsed = Number(value);
		return Number.isFinite(parsed) ? parsed : undefined;
	};
	const limits: PlanLimit[] = [];
	for (const slot of ["primary", "secondary"]) {
		const windowMinutes = number(`x-codex-${slot}-window-minutes`);
		const usedPercent = number(`x-codex-${slot}-used-percent`);
		if (!windowMinutes || usedPercent === undefined) continue;
		const resetAt = number(`x-codex-${slot}-reset-at`);
		const resetAfter = number(`x-codex-${slot}-reset-after-seconds`);
		const resetsAt = resetAt ? resetAt * 1000 : resetAfter ? Date.now() + resetAfter * 1000 : undefined;
		limits.push({ windowMinutes, usedPercent, resetsAt });
	}
	for (const [slot, windowMinutes] of [["5h", 300], ["7d", 10080]] as const) {
		const utilization = number(`anthropic-ratelimit-unified-${slot}-utilization`);
		if (utilization === undefined) continue;
		const reset = number(`anthropic-ratelimit-unified-${slot}-reset`);
		limits.push({ windowMinutes, usedPercent: utilization * 100, resetsAt: reset ? reset * 1000 : undefined });
	}
	return limits;
}
