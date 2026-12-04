/*
 * Valkyrie example YARA rule — SKELETON ONLY, not a real detection.
 * Demonstrates required metadata fields for rule submission.
 * SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
 */

rule Valkyrie_Skeleton_Example
{
    meta:
        description = "Skeleton rule; replace with a real detection before use"
        author      = "Ride of the Valkyries Authors"
        phase       = "Guard"
        severity    = "info"
        references  = ""

    strings:
        $marker = "VALKYRIE_SKELETON_MARKER" ascii

    condition:
        any of them
}
