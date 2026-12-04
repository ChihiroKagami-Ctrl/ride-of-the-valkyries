/*
 * Valkyrie kernel driver shared definitions.
 * SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
 */

#ifndef VALKYRIE_DRIVER_H
#define VALKYRIE_DRIVER_H

/* IOCTL codes for user-mode -> kernel action requests. */
#define VALKYRIE_IOCTL_BASE 0x800
#define IOCTL_VALKYRIE_ENFORCE \
    CTL_CODE(FILE_DEVICE_UNKNOWN, VALKYRIE_IOCTL_BASE + 0x1, METHOD_BUFFERED, FILE_WRITE_DATA)
#define IOCTL_VALKYRIE_QUERY_STATUS \
    CTL_CODE(FILE_DEVICE_UNKNOWN, VALKYRIE_IOCTL_BASE + 0x2, METHOD_BUFFERED, FILE_READ_DATA)

/* Action identifiers mirror valkyrie_core::Action in the Rust engine. */
typedef enum _VALKYRIE_ACTION {
    ValkyrieActionTerminateProcess = 1,
    ValkyrieActionIsolateNetwork = 2,
    ValkyrieActionQuarantineFile = 3,
    ValkyrieActionCaptureMemory = 4
} VALKYRIE_ACTION;

#endif /* VALKYRIE_DRIVER_H */
