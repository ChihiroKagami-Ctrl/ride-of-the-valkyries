/*
 * Valkyrie minimal kernel driver.
 *
 * Scope (deliberately narrow):
 *   - process/image/file callbacks for strategy enforcement
 *   - tamper protection of own objects
 *   - execution of response actions requested by user space
 *
 * NOT here: scanning, parsing, heuristics, or rule evaluation. Those belong in
 * the user-space Rust engine. See docs/architecture for the asymmetric design.
 *
 * SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
 */

#include <ntddk.h>

#define VALKYRIE_DEVICE_NAME L"\\Device\\Valkyrie"
#define VALKYRIE_SYMLINK_NAME L"\\??\\Valkyrie"

typedef struct _VALKYRIE_DEVICE_EXTENSION {
    PDEVICE_OBJECT DeviceObject;
    BOOLEAN EnforcementEnabled;
} VALKYRIE_DEVICE_EXTENSION, *PVALKYRIE_DEVICE_EXTENSION;

DRIVER_INITIALIZE DriverEntry;
DRIVER_UNLOAD ValkyrieDriverUnload;

#pragma alloc_text(INIT, DriverEntry)
#pragma alloc_text(PAGE, ValkyrieDriverUnload)

NTSTATUS
DriverEntry(
    _In_ PDRIVER_OBJECT DriverObject,
    _In_ PUNICODE_STRING RegistryPath
    )
{
    UNREFERENCED_PARAMETER(RegistryPath);

    PDEVICE_OBJECT deviceObject = NULL;
    UNICODE_STRING deviceName;
    UNICODE_STRING symlinkName;
    NTSTATUS status;

    RtlInitUnicodeString(&deviceName, VALKYRIE_DEVICE_NAME);
    RtlInitUnicodeString(&symlinkName, VALKYRIE_SYMLINK_NAME);

    status = IoCreateDevice(
        DriverObject,
        sizeof(VALKYRIE_DEVICE_EXTENSION),
        &deviceName,
        FILE_DEVICE_UNKNOWN,
        0,
        FALSE,
        &deviceObject
        );
    if (!NT_SUCCESS(status)) {
        return status;
    }

    PVALKYRIE_DEVICE_EXTENSION ext =
        (PVALKYRIE_DEVICE_EXTENSION)deviceObject->DeviceExtension;
    ext->DeviceObject = deviceObject;
    ext->EnforcementEnabled = FALSE;

    status = IoCreateSymbolicLink(&symlinkName, &deviceName);
    if (!NT_SUCCESS(status)) {
        IoDeleteDevice(deviceObject);
        return status;
    }

    DriverObject->DriverUnload = ValkyrieDriverUnload;

    /* TODO: register process/image/file callbacks and device I/O dispatch. */
    return STATUS_SUCCESS;
}

VOID
ValkyrieDriverUnload(
    _In_ PDRIVER_OBJECT DriverObject
    )
{
    PAGED_CODE();

    UNICODE_STRING symlinkName;
    RtlInitUnicodeString(&symlinkName, VALKYRIE_SYMLINK_NAME);
    IoDeleteSymbolicLink(&symlinkName);

    if (DriverObject->DeviceObject != NULL) {
        IoDeleteDevice(DriverObject->DeviceObject);
    }
}
