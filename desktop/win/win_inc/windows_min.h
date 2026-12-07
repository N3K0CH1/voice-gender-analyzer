#ifndef VGA_WIN_INC_WINDOWS_MIN_H
#define VGA_WIN_INC_WINDOWS_MIN_H

#include <stdint.h>
#include <stddef.h>

#ifndef MSABI
#define MSABI __attribute__((ms_abi))
#endif

typedef uint32_t DWORD;
typedef int32_t  LONG;
typedef uint16_t WORD;
typedef int32_t  BOOL;
typedef uint64_t WPARAM;
typedef int64_t  LPARAM;
typedef int64_t  LRESULT;
typedef void *   HANDLE;
typedef void *   HWND;
typedef void *   HDC;
typedef void *   HBITMAP;
typedef void *   HBRUSH;
typedef void *   HPEN;
typedef void *   HFONT;
typedef void *   HGDIOBJ;
typedef void *   HINSTANCE;
typedef void *   HICON;
typedef void *   HCURSOR;
typedef void *   HMENU;
typedef void *   HWAVEIN;
typedef void *   HWAVEOUT;
#define INVALID_HANDLE_VALUE ((HANDLE)(int64_t)(-1))
#ifndef FILE_SHARE_WRITE
#define FILE_SHARE_WRITE          0x00000002U
#endif
#ifndef FILE_FLAG_SEQUENTIAL_SCAN
#define FILE_FLAG_SEQUENTIAL_SCAN 0x08000000U
#endif

typedef struct { int32_t left, top, right, bottom; } RECT;
typedef struct { int32_t x, y; } POINT;

typedef struct {
    POINT ptReserved;
    POINT ptMaxSize;
    POINT ptMaxPosition;
    POINT ptMinTrackSize;
    POINT ptMaxTrackSize;
} MINMAXINFO;

typedef struct {
    uint32_t cbSize;
    uint32_t dwFlags;
    HWND     hwndTrack;
    uint32_t dwHoverTime;
    uint32_t _pad;
} TRACKMOUSEEVENT;

typedef struct {
    uint32_t cbSize;
    RECT     rcMonitor;
    RECT     rcWork;
    uint32_t dwFlags;
} MONITORINFO;

/* Win32 style, message, hit-test, clipboard, sound & cursor constants */
#ifndef WS_POPUP
#define WS_POPUP         0x80000000U
#define WS_THICKFRAME    0x00040000U
#define WS_MINIMIZEBOX   0x00020000U
#define WS_MAXIMIZEBOX   0x00010000U
#define WS_SYSMENU       0x00080000U
#define WS_CLIPCHILDREN  0x02000000U
#endif

#ifndef WM_NCCALCSIZE
#define WM_GETMINMAXINFO 0x0024U
#define WM_NCCALCSIZE    0x0083U
#define WM_NCHITTEST     0x0084U
#define WM_KEYDOWN       0x0100U
#define WM_SYSCOMMAND    0x0112U
#define WM_MOUSEMOVE     0x0200U
#define WM_LBUTTONDOWN   0x0201U
#define WM_LBUTTONUP     0x0202U
#define WM_MOUSEWHEEL    0x020AU
#define WM_MOUSELEAVE    0x02A3U
#endif

#ifndef HTCLIENT
#define HTCLIENT         1
#define HTCAPTION        2
#define HTLEFT           10
#define HTRIGHT          11
#define HTTOP            12
#define HTTOPLEFT        13
#define HTTOPRIGHT       14
#define HTBOTTOM         15
#define HTBOTTOMLEFT     16
#define HTBOTTOMRIGHT    17
#endif

#ifndef SC_MINIMIZE
#define SC_MINIMIZE      0xF020U
#define SC_MAXIMIZE      0xF030U
#define SC_CLOSE         0xF060U
#define SC_RESTORE       0xF120U
#endif

#ifndef SW_MINIMIZE
#define SW_SHOWNORMAL    1
#define SW_SHOWMAXIMIZED 3
#define SW_MINIMIZE      6
#define SW_RESTORE       9
#endif

#define TME_LEAVE             0x00000002U
#define SPI_GETWORKAREA       0x0030U
#define MONITOR_DEFAULTTONEAREST 0x00000002U
#define GMEM_MOVEABLE         0x0002U
#define CF_UNICODETEXT        13U
#define SND_ASYNC             0x0001U
#define SND_NODEFAULT         0x0002U
#define SND_MEMORY            0x0004U

#define VGA_GET_X_LPARAM(lp) ((int)(int16_t)((uint64_t)(lp) & 0xFFFFU))
#define VGA_GET_Y_LPARAM(lp) ((int)(int16_t)(((uint64_t)(lp) >> 16) & 0xFFFFU))
#define VGA_GET_WHEEL_DELTA(wp) ((int)(int16_t)(((uint64_t)(wp) >> 16) & 0xFFFFU))

typedef LRESULT (MSABI *WNDPROC)(HWND, uint32_t, WPARAM, LPARAM);

typedef struct {
    uint32_t cbSize;
    uint32_t style;
    WNDPROC  lpfnWndProc;
    int32_t  cbClsExtra;
    int32_t  cbWndExtra;
    HINSTANCE hInstance;
    HICON    hIcon;
    HCURSOR  hCursor;
    HBRUSH   hbrBackground;
    const char *lpszMenuName;
    const char *lpszClassName;
    HICON    hIconSm;
} WNDCLASSEXA;

typedef struct {
    HWND     hwnd;
    uint32_t message;
    uint32_t _pad0;
    WPARAM   wParam;
    LPARAM   lParam;
    uint32_t time;
    POINT    pt;
    uint32_t _pad1;
} MSG;

typedef struct {
    HDC      hdc;
    BOOL     fErase;
    RECT     rcPaint;
    BOOL     fRestore;
    BOOL     fIncUpdate;
    uint8_t  rgbReserved[36];
} PAINTSTRUCT;

typedef struct {
    uint32_t    lStructSize;
    HWND        hwndOwner;
    HINSTANCE   hInstance;
    const char *lpstrFilter;
    char       *lpstrCustomFilter;
    uint32_t    nMaxCustFilter;
    uint32_t    nFilterIndex;
    char       *lpstrFile;
    uint32_t    nMaxFile;
    char       *lpstrFileTitle;
    uint32_t    nMaxFileTitle;
    const char *lpstrInitialDir;
    const char *lpstrTitle;
    uint32_t    Flags;
    uint16_t    nFileOffset;
    uint16_t    nFileExtension;
    const char *lpstrDefExt;
    uint64_t    lCustData;
    void       *lpfnHook;
    const char *lpTemplateName;
    void       *pvReserved;
    uint32_t    dwReserved;
    uint32_t    FlagsEx;
} OPENFILENAMEA;

#pragma pack(push, 1)
typedef struct {
    uint16_t wFormatTag;
    uint16_t nChannels;
    uint32_t nSamplesPerSec;
    uint32_t nAvgBytesPerSec;
    uint16_t nBlockAlign;
    uint16_t wBitsPerSample;
    uint16_t cbSize;
} WAVEFORMATEX;

typedef struct {
    uint16_t wMid;
    uint16_t wPid;
    uint32_t vDriverVersion;
    char     szPname[32];
    uint32_t dwFormats;
    uint16_t wChannels;
    uint16_t wReserved1;
} WAVEINCAPSA;

typedef struct {
    uint16_t wMid;
    uint16_t wPid;
    uint32_t vDriverVersion;
    char     szPname[32];
    uint32_t dwFormats;
    uint16_t wChannels;
    uint16_t wReserved1;
    uint32_t dwSupport;
} WAVEOUTCAPSA;
#pragma pack(pop)

typedef struct {
    char    *lpData;
    uint32_t dwBufferLength;
    uint32_t dwBytesRecorded;
    uint64_t dwUser;
    uint32_t dwFlags;
    uint32_t dwLoops;
    void    *lpNext;
    uint64_t reserved;
} WAVEHDR;

typedef struct {
    void    *DebugInfo;
    int32_t  LockCount;
    int32_t  RecursionCount;
    void    *OwningThread;
    void    *LockSemaphore;
    uint64_t SpinCount;
} CRITICAL_SECTION;

typedef struct {
    uint32_t biSize;
    int32_t  biWidth;
    int32_t  biHeight;
    uint16_t biPlanes;
    uint16_t biBitCount;
    uint32_t biCompression;
    uint32_t biSizeImage;
    int32_t  biXPelsPerMeter;
    int32_t  biYPelsPerMeter;
    uint32_t biClrUsed;
    uint32_t biClrImportant;
} BITMAPINFOHEADER;

typedef struct {
    BITMAPINFOHEADER bmiHeader;
    uint32_t         bmiColors[1];
} BITMAPINFO;

typedef struct {
    uint16_t wYear, wMonth, wDayOfWeek, wDay, wHour, wMinute, wSecond, wMilliseconds;
} SYSTEMTIME;

#define DIB_RGB_COLORS 0U

/* KERNEL32 */
extern void   (MSABI *__imp_ExitProcess)(uint32_t);
extern char * (MSABI *__imp_GetCommandLineA)(void);
extern HINSTANCE (MSABI *__imp_GetModuleHandleA)(const char *);
extern HANDLE (MSABI *__imp_GetStdHandle)(uint32_t);
extern HANDLE (MSABI *__imp_CreateThread)(void *, size_t, uint32_t (MSABI *)(void *), void *, uint32_t, uint32_t *);
extern BOOL   (MSABI *__imp_CloseHandle)(HANDLE);
extern uint32_t (MSABI *__imp_WaitForSingleObject)(HANDLE, uint32_t);
extern void   (MSABI *__imp_Sleep)(uint32_t);
extern uint32_t (MSABI *__imp_GetTickCount)(void);
extern BOOL   (MSABI *__imp_QueryPerformanceCounter)(int64_t *);
extern BOOL   (MSABI *__imp_QueryPerformanceFrequency)(int64_t *);
extern void   (MSABI *__imp_GetLocalTime)(SYSTEMTIME *);
extern void   (MSABI *__imp_InitializeCriticalSection)(CRITICAL_SECTION *);
extern void   (MSABI *__imp_EnterCriticalSection)(CRITICAL_SECTION *);
extern void   (MSABI *__imp_LeaveCriticalSection)(CRITICAL_SECTION *);
extern void   (MSABI *__imp_DeleteCriticalSection)(CRITICAL_SECTION *);
extern void * (MSABI *__imp_GlobalAlloc)(uint32_t, size_t);
extern void * (MSABI *__imp_GlobalLock)(void *);
extern BOOL   (MSABI *__imp_GlobalUnlock)(void *);
extern void * (MSABI *__imp_GlobalFree)(void *);
extern HANDLE (MSABI *__imp_CreateFileA)(const char *, uint32_t, uint32_t, void *, uint32_t, uint32_t, HANDLE);
extern BOOL   (MSABI *__imp_ReadFile)(HANDLE, void *, uint32_t, uint32_t *, void *);
extern BOOL   (MSABI *__imp_WriteFile)(HANDLE, const void *, uint32_t, uint32_t *, void *);
extern BOOL   (MSABI *__imp_GetFileSizeEx)(HANDLE, int64_t *);

/* USER32 */
extern uint16_t (MSABI *__imp_RegisterClassExA)(const WNDCLASSEXA *);
extern HWND   (MSABI *__imp_CreateWindowExA)(uint32_t, const char *, const char *, uint32_t, int, int, int, int, HWND, HMENU, HINSTANCE, void *);
extern BOOL   (MSABI *__imp_ShowWindow)(HWND, int);
extern BOOL   (MSABI *__imp_UpdateWindow)(HWND);
extern BOOL   (MSABI *__imp_GetMessageA)(MSG *, HWND, uint32_t, uint32_t);
extern BOOL   (MSABI *__imp_TranslateMessage)(const MSG *);
extern LRESULT (MSABI *__imp_DispatchMessageA)(const MSG *);
extern LRESULT (MSABI *__imp_DefWindowProcA)(HWND, uint32_t, WPARAM, LPARAM);
extern void   (MSABI *__imp_PostQuitMessage)(int);
extern HDC    (MSABI *__imp_BeginPaint)(HWND, PAINTSTRUCT *);
extern BOOL   (MSABI *__imp_EndPaint)(HWND, const PAINTSTRUCT *);
extern BOOL   (MSABI *__imp_InvalidateRect)(HWND, const RECT *, BOOL);
extern BOOL   (MSABI *__imp_GetClientRect)(HWND, RECT *);
extern uint64_t (MSABI *__imp_SetTimer)(HWND, uint64_t, uint32_t, void *);
extern BOOL   (MSABI *__imp_KillTimer)(HWND, uint64_t);
extern int    (MSABI *__imp_MessageBoxA)(HWND, const char *, const char *, uint32_t);
extern HCURSOR (MSABI *__imp_LoadCursorA)(HINSTANCE, const char *);
extern HICON   (MSABI *__imp_LoadIconA)(HINSTANCE, const char *);
extern BOOL   (MSABI *__imp_SetWindowTextA)(HWND, const char *);
extern BOOL   (MSABI *__imp_SetWindowTextW)(HWND, const uint16_t *);
extern BOOL   (MSABI *__imp_MoveWindow)(HWND, int, int, int, int, BOOL);
extern LRESULT (MSABI *__imp_SendMessageA)(HWND, uint32_t, WPARAM, LPARAM);
extern BOOL   (MSABI *__imp_PostMessageA)(HWND, uint32_t, WPARAM, LPARAM);
extern int    (MSABI *__imp_FillRect)(HDC, const RECT *, HBRUSH);
extern int    (MSABI *__imp_DrawTextA)(HDC, const char *, int, RECT *, uint32_t);
extern int    (MSABI *__imp_DrawTextW)(HDC, const uint16_t *, int, RECT *, uint32_t);
extern BOOL   (MSABI *__imp_DestroyWindow)(HWND);
extern HWND   (MSABI *__imp_SetCapture)(HWND);
extern BOOL   (MSABI *__imp_ReleaseCapture)(void);
extern BOOL   (MSABI *__imp_TrackMouseEvent)(TRACKMOUSEEVENT *);
extern BOOL   (MSABI *__imp_IsZoomed)(HWND);
extern BOOL   (MSABI *__imp_OpenClipboard)(HWND);
extern BOOL   (MSABI *__imp_EmptyClipboard)(void);
extern void * (MSABI *__imp_SetClipboardData)(uint32_t, void *);
extern BOOL   (MSABI *__imp_CloseClipboard)(void);
extern BOOL   (MSABI *__imp_GetCursorPos)(POINT *);
extern BOOL   (MSABI *__imp_ScreenToClient)(HWND, POINT *);
extern HCURSOR (MSABI *__imp_SetCursor)(HCURSOR);
extern BOOL   (MSABI *__imp_SystemParametersInfoA)(uint32_t, uint32_t, void *, uint32_t);
extern HANDLE (MSABI *__imp_MonitorFromWindow)(HWND, uint32_t);
extern BOOL   (MSABI *__imp_GetMonitorInfoA)(HANDLE, MONITORINFO *);
extern BOOL   (MSABI *__imp_SetProcessDPIAware)(void);

/* GDI32 */
extern HDC     (MSABI *__imp_CreateCompatibleDC)(HDC);
extern HBITMAP (MSABI *__imp_CreateCompatibleBitmap)(HDC, int, int);
extern HBITMAP (MSABI *__imp_CreateDIBSection)(HDC, const BITMAPINFO *, uint32_t, void **, HANDLE, uint32_t);
extern BOOL    (MSABI *__imp_GdiFlush)(void);
extern HGDIOBJ (MSABI *__imp_SelectObject)(HDC, HGDIOBJ);
extern BOOL    (MSABI *__imp_DeleteObject)(HGDIOBJ);
extern BOOL    (MSABI *__imp_DeleteDC)(HDC);
extern BOOL    (MSABI *__imp_BitBlt)(HDC, int, int, int, int, HDC, int, int, uint32_t);
extern HBRUSH  (MSABI *__imp_CreateSolidBrush)(uint32_t);
extern HPEN    (MSABI *__imp_CreatePen)(int, int, uint32_t);
extern HFONT   (MSABI *__imp_CreateFontA)(int, int, int, int, int, uint32_t, uint32_t, uint32_t, uint32_t, uint32_t, uint32_t, uint32_t, uint32_t, const char *);
extern uint32_t (MSABI *__imp_SetTextColor)(HDC, uint32_t);
extern int     (MSABI *__imp_SetBkMode)(HDC, int);
extern BOOL    (MSABI *__imp_TextOutA)(HDC, int, int, const char *, int);
extern BOOL    (MSABI *__imp_TextOutW)(HDC, int, int, const uint16_t *, int);
extern BOOL    (MSABI *__imp_RoundRect)(HDC, int, int, int, int, int, int);
extern BOOL    (MSABI *__imp_Rectangle)(HDC, int, int, int, int);
extern BOOL    (MSABI *__imp_Ellipse)(HDC, int, int, int, int);
extern BOOL    (MSABI *__imp_MoveToEx)(HDC, int, int, POINT *);
extern BOOL    (MSABI *__imp_LineTo)(HDC, int, int);
extern BOOL    (MSABI *__imp_Polygon)(HDC, const POINT *, int);
extern HGDIOBJ (MSABI *__imp_GetStockObject)(int);
extern int     (MSABI *__imp_SaveDC)(HDC);
extern BOOL    (MSABI *__imp_RestoreDC)(HDC, int);
extern int     (MSABI *__imp_IntersectClipRect)(HDC, int, int, int, int);

/* COMDLG32 */
extern BOOL (MSABI *__imp_GetOpenFileNameA)(OPENFILENAMEA *);
extern BOOL (MSABI *__imp_GetSaveFileNameA)(OPENFILENAMEA *);

/* SHELL32 */
extern void      (MSABI *__imp_DragAcceptFiles)(HWND, BOOL);
extern uint32_t  (MSABI *__imp_DragQueryFileA)(void *, uint32_t, char *, uint32_t);
extern void      (MSABI *__imp_DragFinish)(void *);

/* WINMM */
extern uint32_t (MSABI *__imp_waveInGetNumDevs)(void);
extern uint32_t (MSABI *__imp_waveInGetDevCapsA)(uint64_t, WAVEINCAPSA *, uint32_t);
extern uint32_t (MSABI *__imp_waveOutGetNumDevs)(void);
extern uint32_t (MSABI *__imp_waveOutGetDevCapsA)(uint64_t, WAVEOUTCAPSA *, uint32_t);
extern uint32_t (MSABI *__imp_waveInOpen)(HWAVEIN *, uint32_t, const WAVEFORMATEX *, uint64_t, uint64_t, uint32_t);
extern uint32_t (MSABI *__imp_waveInPrepareHeader)(HWAVEIN, WAVEHDR *, uint32_t);
extern uint32_t (MSABI *__imp_waveInUnprepareHeader)(HWAVEIN, WAVEHDR *, uint32_t);
extern uint32_t (MSABI *__imp_waveInAddBuffer)(HWAVEIN, WAVEHDR *, uint32_t);
extern uint32_t (MSABI *__imp_waveInStart)(HWAVEIN);
extern uint32_t (MSABI *__imp_waveInStop)(HWAVEIN);
extern uint32_t (MSABI *__imp_waveInReset)(HWAVEIN);
extern uint32_t (MSABI *__imp_waveInClose)(HWAVEIN);
extern uint32_t (MSABI *__imp_waveOutOpen)(HWAVEOUT *, uint32_t, const WAVEFORMATEX *, uint64_t, uint64_t, uint32_t);
extern uint32_t (MSABI *__imp_waveOutPrepareHeader)(HWAVEOUT, WAVEHDR *, uint32_t);
extern uint32_t (MSABI *__imp_waveOutUnprepareHeader)(HWAVEOUT, WAVEHDR *, uint32_t);
extern uint32_t (MSABI *__imp_waveOutWrite)(HWAVEOUT, WAVEHDR *, uint32_t);
extern uint32_t (MSABI *__imp_waveOutReset)(HWAVEOUT);
extern uint32_t (MSABI *__imp_waveOutClose)(HWAVEOUT);

#endif
