"use client"

import { assign, createMachine, fromPromise } from "xstate"
import { z } from "zod"

interface AuthContext {
	apiKey: string
	url: string
	error: string | null
}

type UpdateField = { type: "UPDATE_FIELD"; field: "apiKey" | "url"; value: string }
type Submit = { type: "SUBMIT"; apiKey: string; url: string }
type Cancel = { type: "CANCEL" }

export type AuthEvents = UpdateField | Submit | Cancel

export const authMachine = createMachine({
	types: {} as { context: AuthContext; events: AuthEvents },
	id: "auth",
	context: { apiKey: "", url: "", error: null },
	initial: "prompt",
	states: {
		prompt: {
			on: {
				UPDATE_FIELD: {
					actions: [({ event }) => console.debug("[authMachine] UPDATE_FIELD", event), assign(({ event }) => {
						if (event.field === "apiKey") {
							const parsed = z.string().refine((value) => {
								try {
									// Check length
									if (value.length < 10 || value.length > 32) return false;
									// Check if it starts with "jelli-"
									if (!value.startsWith("jelli-")) return false;
									return true;
								} catch {
									return false;
								}
							}).safeParse(event.value)
							if (!parsed.success) return { error: parsed.error.message }
							return { apiKey: parsed.data }
						}
						if (event.field === "url") {
							const parsed = z.url().safeParse(event.value)
							if (!parsed.success) return { error: parsed.error.message }
							return { url: parsed.data }
						}
						return {}
					})],
				},
				SUBMIT: {
					target: "saving", actions: async ({ event }) => {
						// Test the API key validity by posting to "/api/api-key/verify"
						if (!event.url) return { error: "URL is required" }
						const response = await fetch(`${event.url}/api/api-key/verify`, {
							credentials: "same-origin",
							method: "POST",
							headers: {
								"Content-Type": "application/json",
							},
							body: JSON.stringify({ apiKey: event.apiKey }),
						})
						if (!response.ok) return { error: "Invalid API key" }
						const data = await response.json()
						console.debug("[authMachine] SUBMIT RESPONSE", data)
						return { apiKey: event.apiKey, url: event.url }
					}
				},
				CANCEL: { target: "cancelled", actions: () => console.debug("[authMachine] CANCEL") },
			},
		},
		saving: {
			invoke: {
				src: fromPromise(({ input }) => {
					const ctx = input as AuthContext
					return window.__TAURI__?.core.invoke("save_credentials", { api_key: ctx.apiKey, url: ctx.url }) as Promise<any>
				}),
				input: ({ context }) => context,
				onDone: { target: "saved", actions: () => console.info("[authMachine] saved") },
				onError: {
					target: "prompt",
					actions: assign(({ event }) => ({ error: String((event as any)?.error ?? (event as any)) })),
				},
			},
		},
		saved: { type: "final" },
		cancelled: { type: "final" },
	},
})

export type AuthSnapshot = ReturnType<typeof authMachine.restoreSnapshot>


