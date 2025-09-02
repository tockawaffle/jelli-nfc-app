"use client"

import { SetupSteps } from "@/types/steps"
import type { Event as TauriEvent } from "@tauri-apps/api/event"
import { assign, createMachine, fromCallback, sendTo } from "xstate"
import { authMachine } from "./auth.machine"

type TauriApi = typeof window.__TAURI__

interface SetupContext {
	ta: TauriApi | null
	taAvailable: boolean
	steps: SetupStep[]
	currentStep: SetupStep | null
	error: SetupStep | null
}

type StepCompletedEvent = { type: "STEP_COMPLETED"; payload: SetupStep }
type StepFailedEvent = { type: "STEP_FAILED"; payload: SetupStep }
type TauriAvailableEvent = { type: "TAURI_AVAILABLE"; available: boolean; tauri: TauriApi | null }
type RetryEvent = { type: "RETRY" }
// events forwarded to child auth machine
type AuthUpdateFieldEvent = { type: "AUTH_UPDATE_FIELD"; field: "apiKey" | "url"; value: string }
type AuthSubmitEvent = { type: "AUTH_SUBMIT"; apiKey: string; url: string }
type AuthCancelEvent = { type: "AUTH_CANCEL" }
type CloseErrorEvent = { type: "CLOSE_ERROR" }

type SetupEvents =
	| StepCompletedEvent
	| StepFailedEvent
	| TauriAvailableEvent
	| RetryEvent
	| AuthUpdateFieldEvent
	| AuthSubmitEvent
	| AuthCancelEvent
	| CloseErrorEvent

export const setupMachine = createMachine({
	types: {} as {
		context: SetupContext
		events: SetupEvents
	},
	id: "setup",
	context: {
		ta: null,
		taAvailable: false,
		steps: [],
		currentStep: null,
		error: null,
	},
	initial: "boot",
	// Keep the Tauri subscription alive for the machine lifetime
	invoke: {
		src: "tauriSubscription",
	},
	on: {
		TAURI_AVAILABLE: {
			actions: [({ event }) => console.debug("[setupMachine] TAURI_AVAILABLE", event), assign(({ event }) => ({ taAvailable: event.available, ta: event.tauri }))],
		},
		STEP_COMPLETED: [
			{
				guard: ({ event }) => event.type === "STEP_COMPLETED" && event.payload.step === SetupSteps.Complete,
				target: ".success",
				actions: [({ event }) => console.debug("[setupMachine] STEP_COMPLETED", event), assign(({ context, event }) => {
					const filtered = context.steps.filter((s) => s.step !== event.payload.step)
					return { steps: [...filtered, event.payload], currentStep: event.payload }
				})],
			},
			{
				actions: [({ event }) => console.debug("[setupMachine] STEP_COMPLETED", event), assign(({ context, event }) => {
					const filtered = context.steps.filter((s) => s.step !== event.payload.step)
					return { steps: [...filtered, event.payload], currentStep: event.payload }
				})],
			},
		],
		STEP_FAILED: [
			{
				guard: ({ event }) => event.type === "STEP_FAILED" && event.payload.step === SetupSteps.CheckUserIsAuthenticated,
				target: ".authFlow",
				actions: [({ event }) => console.warn("[setupMachine] STEP_FAILED (auth)", event), assign(({ context, event }) => {
					const filtered = context.steps.filter((s) => s.step !== event.payload.step)
					return { steps: [...filtered, event.payload], currentStep: event.payload }
				})],
			},
			{
				target: ".errorModal",
				actions: [({ event }) => console.warn("[setupMachine] STEP_FAILED (generic)", event), assign(({ context, event }) => {
					const filtered = context.steps.filter((s) => s.step !== event.payload.step)
					return { steps: [...filtered, event.payload], currentStep: event.payload, error: event.payload }
				})],
			},
		],
		AUTH_UPDATE_FIELD: { actions: [({ event }) => console.debug("[setupMachine] AUTH_UPDATE_FIELD", event), sendTo("authFlow", ({ event }) => ({ type: "UPDATE_FIELD", field: (event as any).field, value: (event as any).value }))] },
		AUTH_SUBMIT: { actions: [({ event }) => console.debug("[setupMachine] AUTH_SUBMIT", event), sendTo("authFlow", ({ event }) => ({ type: "SUBMIT", apiKey: event.apiKey, url: event.url }))] },
		AUTH_CANCEL: { actions: [() => console.debug("[setupMachine] AUTH_CANCEL"), sendTo("authFlow", { type: "CANCEL" })] },
	},
	states: {
		boot: {
			on: {
				TAURI_AVAILABLE: [
					{ guard: ({ event }) => event.available === false, target: "noTauri" },
					{ target: "running" },
				],
			},
		},
		noTauri: {},
		running: {
			on: {
				RETRY: { actions: "restartSetup" },
			},
		},
		failed: {
			on: {
				RETRY: {
					target: "running",
					actions: [
						assign(() => ({ steps: [], currentStep: null })),
						"restartSetup",
					],
				},
			},
		},
		authFlow: {
			invoke: {
				id: "authFlow",
				src: authMachine,
				onDone: {
					target: "running",
					actions: [() => console.info("[setupMachine] authFlow done → restart setup"), "restartSetup"],
				},
				onError: {
					target: "failed",
				},
			},
		},
		errorModal: {
			on: {
				RETRY: {
					target: "running",
					actions: [assign(() => ({ steps: [], currentStep: null, error: null })), "restartSetup"],
				},
				CLOSE_ERROR: {
					target: "failed",
					actions: assign(() => ({ error: null })),
				},
			},
		},
		success: { type: "final" },
	},
}, {
	guards: {},
	actions: {
		restartSetup: ({ context }) => {
			try {
				console.info("[setupMachine] invoking setup")
				context.ta?.core.invoke("setup")
			} catch (err) {
				console.error("[Jelli NFC] Failed to re-invoke setup:", err)
			}
		},
	},
	actors: {
		tauriSubscription: fromCallback(({ sendBack }) => {
			if (typeof window === "undefined" || !window.__TAURI__) {
				sendBack({ type: "TAURI_AVAILABLE", available: false, tauri: null })
				return () => { }
			}
			const tauri = window.__TAURI__
			sendBack({ type: "TAURI_AVAILABLE", available: true, tauri })
			const unsubs: Array<() => void> = []
			// Register listeners
			tauri.event
				.listen("setup_step_completed", (event: TauriEvent<SetupStep>) => {
					try {
						sendBack({ type: "STEP_COMPLETED", payload: event.payload as SetupStep })
					} catch (err) {
						console.error("[Jelli NFC] Error handling setup_step_completed:", err)
					}
				})
				.then((unlisten: () => void) => unsubs.push(unlisten))
				.catch((err: unknown) => console.error("[Jelli NFC] Failed to listen setup_step_completed:", err))

			tauri.event
				.listen("setup_step_failed", (event: TauriEvent<SetupStep>) => {
					try {
						sendBack({ type: "STEP_FAILED", payload: event.payload as SetupStep })
					} catch (err) {
						console.error("[Jelli NFC] Error handling setup_step_failed:", err)
					}
				})
				.then((unlisten: () => void) => unsubs.push(unlisten))
				.catch((err: unknown) => console.error("[Jelli NFC] Failed to listen setup_step_failed:", err))

			// Kick off setup
			tauri.core
				.invoke("setup")
				.catch((err: unknown) => console.error("[Jelli NFC] Setup invoke error:", err))

			return () => {
				unsubs.forEach((u) => {
					try {
						u()
					} catch { }
				})
			}
		}),
	},
})

// Guards
export const isCompleteEvent = ({ event }: { event: SetupEvents }) =>
	(event.type === "STEP_COMPLETED" && event.payload.step === SetupSteps.Complete)

export type SetupStateSnapshot = ReturnType<typeof setupMachine.restoreSnapshot>


