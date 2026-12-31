import * as assert from "node:assert"
import {
    AnalysisStatus,
    AnalysisStatusBarController,
    formatStatusLabel,
    formatStatusTooltip
} from "../../analysisStatus"

suite("AnalysisStatus Controller Unit Tests", () => {
    test("formatStatusLabel maps phases correctly", () => {
        const base: AnalysisStatus = {
            session: 1,
            sequence: 1,
            phase: "starting",
            mode: "local",
            discoveredFiles: 0,
            indexedFiles: 0,
            analyzedFiles: 0,
            complete: false
        }

        assert.strictEqual(formatStatusLabel({ ...base, phase: "starting" }), "$(sync~spin) Telos: Starting")
        assert.strictEqual(formatStatusLabel({ ...base, phase: "selectingCore" }), "$(sync~spin) Telos: Loading core")
        assert.strictEqual(formatStatusLabel({ ...base, phase: "indexing", discoveredFiles: 10 }), "$(sync~spin) Telos: Indexing · 10 files")
        assert.strictEqual(formatStatusLabel({ ...base, phase: "analyzing", currentUri: "file:///workspace/main.telos" }), "$(sync~spin) Telos: Analyzing current file")
        assert.strictEqual(formatStatusLabel({ ...base, phase: "analyzing" }), "$(sync~spin) Telos: Analyzing workspace")
        assert.strictEqual(formatStatusLabel({ ...base, phase: "publishing" }), "$(sync~spin) Telos: Updating")
        assert.strictEqual(formatStatusLabel({ ...base, phase: "ready" }), "$(check) Telos: Ready")
        assert.strictEqual(formatStatusLabel({ ...base, phase: "error" }), "$(error) Telos: Error")
    })

    test("formatStatusTooltip includes counts and details", () => {
        const status: AnalysisStatus = {
            session: 1,
            sequence: 2,
            phase: "indexing",
            step: "discovering",
            mode: "workspace",
            currentUri: "file:///workspace/lib.telos",
            discoveredFiles: 15,
            indexedFiles: 10,
            analyzedFiles: 2,
            generation: 5,
            complete: false,
            message: "indexing in progress"
        }

        const tooltip = formatStatusTooltip(status)
        const value = tooltip.value

        assert.ok(value.includes("**Telos Analysis Status**"))
        assert.ok(value.includes("- **Phase**: `indexing` (discovering)"))
        assert.ok(value.includes("- **Mode**: `workspace`"))
        assert.ok(value.includes("- **Discovered Files**: `15`"))
        assert.ok(value.includes("- **Indexed Files**: `10`"))
        assert.ok(value.includes("- **Analyzed Files**: `2`"))
        assert.ok(value.includes("- **Semantic Generation**: `5`"))
        assert.ok(value.includes("- **Message**: indexing in progress"))
    })

    test("handleStatus enforces session and sequence monotonic reduction", () => {
        const controller = new AnalysisStatusBarController()

        const status1: AnalysisStatus = {
            session: 1,
            sequence: 1,
            phase: "starting",
            mode: "local",
            discoveredFiles: 0,
            indexedFiles: 0,
            analyzedFiles: 0,
            complete: false
        }

        assert.strictEqual(controller.handleStatus(status1), true)
        assert.strictEqual(controller.getLastStatus()?.sequence, 1)

        // Stale sequence in same session -> rejected
        const staleSeq: AnalysisStatus = { ...status1, sequence: 1, phase: "ready" }
        assert.strictEqual(controller.handleStatus(staleSeq), false)
        assert.strictEqual(controller.getLastStatus()?.phase, "starting")

        // Newer sequence in same session -> accepted
        const newerSeq: AnalysisStatus = { ...status1, sequence: 2, phase: "indexing" }
        assert.strictEqual(controller.handleStatus(newerSeq), true)
        assert.strictEqual(controller.getLastStatus()?.phase, "indexing")

        // Older session -> rejected
        const olderSession: AnalysisStatus = { ...status1, session: 0, sequence: 10, phase: "ready" }
        assert.strictEqual(controller.handleStatus(olderSession), false)

        // Newer session with lower sequence -> accepted
        const newerSession: AnalysisStatus = { ...status1, session: 2, sequence: 1, phase: "selectingCore" }
        assert.strictEqual(controller.handleStatus(newerSession), true)
        assert.strictEqual(controller.getLastStatus()?.session, 2)

        controller.dispose()
    })

    test("debounces spinner when transitioning rapidly from ready to analyzing and back", async () => {
        const controller = new AnalysisStatusBarController({ spinnerDebounceMs: 150, slowTaskToastMs: 2000 })
        const base: AnalysisStatus = {
            session: 1,
            sequence: 1,
            phase: "ready",
            mode: "local",
            discoveredFiles: 1,
            indexedFiles: 1,
            analyzedFiles: 1,
            complete: true
        }

        controller.handleStatus(base)
        assert.strictEqual(controller.getDisplayedText(), "$(check) Telos: Ready")

        // Transition to analyzing: should NOT flash spinner immediately
        controller.handleStatus({ ...base, sequence: 2, phase: "analyzing", complete: false })
        assert.strictEqual(controller.getDisplayedText(), "$(check) Telos: Ready")

        // Return to ready before 150 ms elapses
        await new Promise(resolve => setTimeout(resolve, 40))
        controller.handleStatus({ ...base, sequence: 3, phase: "ready", complete: true })
        assert.strictEqual(controller.getDisplayedText(), "$(check) Telos: Ready")

        // Even after debounce window passes, status must remain Ready
        await new Promise(resolve => setTimeout(resolve, 140))
        assert.strictEqual(controller.getDisplayedText(), "$(check) Telos: Ready")

        controller.dispose()
    })

    test("shows spinner when analyzing persists beyond debounce window", async () => {
        const controller = new AnalysisStatusBarController({ spinnerDebounceMs: 40, slowTaskToastMs: 2000 })
        const base: AnalysisStatus = {
            session: 1,
            sequence: 1,
            phase: "ready",
            mode: "local",
            discoveredFiles: 1,
            indexedFiles: 1,
            analyzedFiles: 1,
            complete: true
        }

        controller.handleStatus(base)
        assert.strictEqual(controller.getDisplayedText(), "$(check) Telos: Ready")

        controller.handleStatus({ ...base, sequence: 2, phase: "analyzing", complete: false })
        assert.strictEqual(controller.getDisplayedText(), "$(check) Telos: Ready")

        await new Promise(resolve => setTimeout(resolve, 70))
        assert.strictEqual(controller.getDisplayedText(), "$(sync~spin) Telos: Analyzing workspace")

        controller.dispose()
    })

    test("fires slow-task notification once per sustained busy span", async () => {
        const notices: string[] = []
        const controller = new AnalysisStatusBarController({
            spinnerDebounceMs: 0,
            slowTaskToastMs: 40,
            onSlowTask: status => notices.push(status.phase)
        })
        const base: AnalysisStatus = {
            session: 1,
            sequence: 1,
            phase: "indexing",
            mode: "workspace",
            discoveredFiles: 5,
            indexedFiles: 1,
            analyzedFiles: 0,
            complete: false
        }

        controller.handleStatus(base)
        await new Promise(resolve => setTimeout(resolve, 70))
        assert.deepStrictEqual(notices, ["indexing"])

        // Further busy updates in same span should not re-notify
        controller.handleStatus({ ...base, sequence: 2, phase: "analyzing" })
        await new Promise(resolve => setTimeout(resolve, 70))
        assert.deepStrictEqual(notices, ["indexing"])

        // Resetting via ready allows future slow spans to notify again
        controller.handleStatus({ ...base, sequence: 3, phase: "ready", complete: true })
        controller.handleStatus({ ...base, sequence: 4, phase: "analyzing" })
        await new Promise(resolve => setTimeout(resolve, 70))
        assert.deepStrictEqual(notices, ["indexing", "analyzing"])

        controller.dispose()
    })
})
