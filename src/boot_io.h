/* SPDX-License-Identifier: GPL-2.0-only */
#pragma once
#include "port.h"
#include "uefi_lang.h"
EFI_STATUS GuBootOpen(EFI_HANDLE,EFI_SYSTEM_TABLE *);
EFI_STATUS GuBootLoadAssets(VOID);
EFI_STATUS GuBootLoadWindows(VOID);
/* The operator's key, or GU_CHOICE_AUTOMATIC after a setup that was confirmed in Windows. */
#define GU_CHOICE_AUTOMATIC L'A'
EFI_STATUS GuBootChoose(CHAR16 *);
EFI_STATUS GuBootWindows(VOID);
EFI_STATUS GuBootSyncLog(VOID);
EFI_STATUS GuBootClose(VOID);
VOID GuBootSay(const CHAR16 *);
VOID GuBootEnableLargeConsole(VOID);
VOID GuBootSilence(VOID);
VOID GuBootUnsilence(VOID);
VOID GuBootHalt(VOID);
/* The screen of the setup from Windows: one block in the middle, every step in its own row. */
typedef enum {
  GU_SETUP_CARD,      /* 1 of 4 is done */
  GU_SETUP_FILES,     /* 2 of 4 is done */
  GU_SETUP_UNLOCKING, /* steps 3 and 4 follow, and the picture may be gone for a moment */
  GU_SETUP_SCREEN,    /* 3 of 4 is done */
  GU_SETUP_DONE,      /* 4 of 4 is done */
  GU_SETUP_DONE_S3,   /* the same, and the unlock stays on after sleep mode */
} GU_SETUP_STEP;
VOID GuSetupShow(GU_SETUP_STEP step);
/* The step that follows the last one did not work. reason: a text of the menu, or GU_STR_COUNT. */
VOID GuSetupFailed(UINT32 reason);
/* Counts down until Windows starts. */
VOID GuSetupLeave(BOOLEAN worked);
VOID GuBootAppendLog(const char *Format, ...);
/* v0.5.4: diagnostics log only while the USB log is open (GuLog faults otherwise). */
BOOLEAN GuBootLogOpen(VOID);
EFI_HANDLE GuBootGetTargetEspVolume(VOID);
const CHAR16 *GuBootGetLogPath(VOID);
/* MindAllik v1.3.3 / v1.3.4 Boot-Loop Safeguard: ATTEMPT.FLG */
BOOLEAN GuCheckSafeguardFlag(VOID);
EFI_STATUS GuSetSafeguardFlag(VOID);
EFI_STATUS GuClearSafeguardFlag(VOID);
/* Windows lets the older driver rest for the start of an update. Nothing to skip for the menu. */
VOID GuDropPauseFromWindows(VOID);
/* DXE safety escape hatches (refs #45): DISABLE.FLG, non-destructive ESC/setup
 * key notifies (SimpleTextInputEx), OsIndications FW-UI check, 3-strike DXE_PEND.CNT */
BOOLEAN GuCheckDisableFlag(VOID);
VOID GuInitDxeKeyNotifies(EFI_SYSTEM_TABLE *t, VOID (*on_setup_key)(VOID));
VOID GuCleanupDxeKeyNotifies(VOID);
BOOLEAN GuCheckEscPressed(EFI_SYSTEM_TABLE *t);
BOOLEAN GuCheckSetupKeyPressed(VOID);
BOOLEAN GuCheckBootToFwUi(EFI_SYSTEM_TABLE *t);
UINT32 GuPeekDxePendingCount(VOID);
EFI_STATUS GuIncrementDxePendingCount(VOID);
EFI_STATUS GuClearDxePendingCount(VOID);
VOID GuBootSetCsmStatus(UINT32 status);
VOID GuBootSetAutoVideo(BOOLEAN known, UINTN targets);
VOID GuBootSetRebarStatus(UINT32 status);
VOID GuBootSetS3Available(BOOLEAN available);
UINT32 GuBootGetLanguage(VOID);
VOID GuBootSetLanguage(UINT32 lang);
const CHAR16 *GuBootUiStr(UINT32 str_id);
