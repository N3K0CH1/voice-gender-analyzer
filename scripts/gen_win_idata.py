#!/usr/bin/env python3
"""Generates GNU x86_64 assembly for the PE32+ .idata section (Descriptors, ILT, IAT, Hint/Names).
Notice ___chkstk_ms is intentionally omitted so any accidental >4 KB Win64 stack probe fails at link time!
"""
import pathlib
import sys

IMPORTS = [
    ("KERNEL32.dll", [
        "ExitProcess", "GetCommandLineA", "GetModuleHandleA", "GetStdHandle", "CreateThread",
        "CloseHandle", "WaitForSingleObject", "Sleep", "GetTickCount",
        "QueryPerformanceCounter", "QueryPerformanceFrequency", "GetLocalTime",
        "InitializeCriticalSection", "EnterCriticalSection", "LeaveCriticalSection",
        "DeleteCriticalSection",
        "GlobalAlloc", "GlobalLock", "GlobalUnlock", "GlobalFree",
        "CreateFileA", "ReadFile", "WriteFile", "GetFileSizeEx",
    ]),
    ("MSVCRT.dll", [
        "malloc", "calloc", "realloc", "free", "qsort", "strtod", "strtol", "atoi", "getenv",
        "memcpy", "memmove", "memset", "memcmp", "strlen", "strcmp", "strncmp",
        "_stricmp", "strcpy", "strncpy", "strcat", "strchr", "strrchr", "strstr",
        "_vsnprintf", "sscanf", "puts", "fopen", "fclose", "fread", "fwrite", "fseek", "ftell",
        "sin", "cos", "tan", "atan", "atan2", "sqrt", "pow", "exp", "log", "log10",
        "fabs", "floor", "ceil", "fmod", "ldexp", "frexp",
    ]),
    ("USER32.dll", [
        "RegisterClassExA", "CreateWindowExA", "ShowWindow", "UpdateWindow",
        "GetMessageA", "TranslateMessage", "DispatchMessageA", "DefWindowProcA",
        "PostQuitMessage", "BeginPaint", "EndPaint", "InvalidateRect", "GetClientRect",
        "SetTimer", "KillTimer", "MessageBoxA", "LoadCursorA", "LoadIconA", "SetWindowTextA", "SetWindowTextW",
        "MoveWindow", "SendMessageA", "PostMessageA", "FillRect", "DrawTextA", "DrawTextW", "DestroyWindow",
        "SetCapture", "ReleaseCapture", "TrackMouseEvent", "IsZoomed",
        "OpenClipboard", "EmptyClipboard", "SetClipboardData", "CloseClipboard",
        "GetCursorPos", "ScreenToClient", "SetCursor", "SystemParametersInfoA",
        "MonitorFromWindow", "GetMonitorInfoA", "SetProcessDPIAware",
    ]),
    ("GDI32.dll", [
        "CreateCompatibleDC", "CreateCompatibleBitmap", "CreateDIBSection", "GdiFlush",
        "SelectObject", "DeleteObject",
        "DeleteDC", "BitBlt", "CreateSolidBrush", "CreatePen", "CreateFontA",
        "SetTextColor", "SetBkMode", "TextOutA", "TextOutW", "RoundRect", "Rectangle",
        "Ellipse", "MoveToEx", "LineTo", "Polygon", "GetStockObject",
        "SaveDC", "RestoreDC", "IntersectClipRect",
    ]),
    ("COMDLG32.dll", [
        "GetOpenFileNameA", "GetSaveFileNameA",
    ]),
    ("SHELL32.dll", [
        "DragAcceptFiles", "DragQueryFileA", "DragFinish",
    ]),
    ("WINMM.dll", [
        "waveInGetNumDevs", "waveInGetDevCapsA", "waveOutGetNumDevs", "waveOutGetDevCapsA",
        "waveInOpen", "waveInPrepareHeader", "waveInUnprepareHeader", "waveInAddBuffer",
        "waveInStart", "waveInStop", "waveInReset", "waveInClose",
        "waveOutOpen", "waveOutPrepareHeader", "waveOutUnprepareHeader", "waveOutWrite",
        "waveOutReset", "waveOutClose",
    ]),
]

BASE = "0x140000000"

def main(out_path: str) -> None:
    lines = [
        '/* Auto-generated PE32+ .idata section */',
        '.section .idata,"aw",@progbits',
        '.align 8',
        '.globl __idata_start',
        '__idata_start:',
    ]
    for i, (dll, _) in enumerate(IMPORTS):
        lines.extend([
            f'    .long __ilt_{i} - {BASE}',
            '    .long 0',
            '    .long 0',
            f'    .long __dllname_{i} - {BASE}',
            f'    .long __iat_{i} - {BASE}',
        ])
    lines.extend([
        '    .long 0, 0, 0, 0, 0',
        '.globl __idata_dir_end',
        '__idata_dir_end:',
        '',
    ])

    lines.append('.align 8')
    for i, (_, funcs) in enumerate(IMPORTS):
        lines.append(f'__ilt_{i}:')
        for fn in funcs:
            lines.append(f'    .quad __hn_{i}_{fn} - {BASE}')
        lines.append('    .quad 0')

    lines.extend(['', '.align 8', '.globl __iat_start', '__iat_start:'])
    for i, (_, funcs) in enumerate(IMPORTS):
        lines.append(f'__iat_{i}:')
        for fn in funcs:
            lines.append(f'.globl __imp_{fn}')
            lines.append(f'__imp_{fn}:')
            lines.append(f'    .quad __hn_{i}_{fn} - {BASE}')
        lines.append('    .quad 0')
    lines.extend(['.globl __iat_end', '__iat_end:', ''])

    for i, (dll, funcs) in enumerate(IMPORTS):
        lines.append(f'__dllname_{i}:')
        lines.append(f'    .asciz "{dll}"')
        for fn in funcs:
            lines.append('.align 2')
            lines.append(f'__hn_{i}_{fn}:')
            lines.append('    .short 0')
            lines.append(f'    .asciz "{fn}"')

    lines.extend([
        '.align 8',
        '.globl __idata_end',
        '__idata_end:',
        '',
    ])
    pathlib.Path(out_path).write_text('\n'.join(lines), encoding='utf-8')
    print(f"Generated {out_path} with {sum(len(f) for _, f in IMPORTS)} imports across {len(IMPORTS)} DLLs.")

if __name__ == '__main__':
    main(sys.argv[1])
