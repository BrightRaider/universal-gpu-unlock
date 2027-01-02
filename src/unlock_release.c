/* SPDX-License-Identifier: GPL-2.0-only */
/* Universal GPU ownership and release adapter. Snapshot/delta strategy adapted from
 * impacifist/Windows-GPU-UNLOCK 9352abd internal-boot/boot/prepare-console.c.
 * Driver identities/code were captured in CAP0001 (Z790, 2026-10-25). No driver code/data patch.
 * No firmware variables, controller reconnects or reset fallback are used.
 */
#include "unlock_release.h"
#include "diag_decode.h"
#include "port.h"
#include "boot_io.h"
#include "profile.h"
#include "sha256.h"
#include "compat/compat.h"
#include "vendor/unlock_610.h"
#include "vendor/gfw_eval.h"
#include "s3_save.h"
#include "s3_resume.h"
#include <Protocol/GraphicsOutput.h>
#include <Protocol/DriverBinding.h>
#include <Protocol/LoadedImage.h>
#include <Protocol/SimpleTextIn.h>
#include <Protocol/SimpleTextOut.h>
#include <IndustryStandard/Acpi10.h>

#define MAX_EDGES 4096
typedef struct {EFI_HANDLE handle,agent,controller;EFI_GUID protocol;UINT32 attributes,count;} EDGE;
typedef struct {UINTN count;EDGE edges[MAX_EDGES];} GRAPH;
typedef struct {
  EFI_SYSTEM_TABLE *table;EFI_HANDLE self,pci,gop,out_agent,gfx_agent,nv_agent;
  EFI_HANDLE console,input,error,pointer_agent,key_agent,usb_host,usb_agent,idle[8];
  EFI_SIMPLE_TEXT_OUTPUT_PROTOCOL *text,*err;
  EFI_SIMPLE_TEXT_INPUT_PROTOCOL *keys;
  UINTN key_reset,key_read;EFI_EVENT key_wait;
  EFI_GRAPHICS_OUTPUT_PROTOCOL *gop_interface;
  EFI_GRAPHICS_OUTPUT_PROTOCOL_MODE mode;
  EFI_GRAPHICS_OUTPUT_MODE_INFORMATION info;
  UINT32 config[64];UINT64 attributes,sync_attrs;
  UINT32 nv_driver_ver;UINTN nv_driver_size;
  EFI_HANDLE stop_image[3];UINTN stop_addr[3];BOOLEAN stop_mem_verified[3];
  UINTN stage,reported_additions,reported_removals;BOOLEAN ready,mutated,claimed,headless,no_screen;
} PLAN;
static PLAN Plan;
static GRAPH Original,Current;
static BOOLEAN OriginalUsb[MAX_EDGES];
static EFI_GUID PciGuid=EFI_PCI_IO_PROTOCOL_GUID,PathGuid=EFI_DEVICE_PATH_PROTOCOL_GUID;
static EFI_GUID GopGuid=EFI_GRAPHICS_OUTPUT_PROTOCOL_GUID,TextGuid=EFI_SIMPLE_TEXT_OUTPUT_PROTOCOL_GUID;
static EFI_GUID InputGuid=EFI_SIMPLE_TEXT_INPUT_PROTOCOL_GUID;
static EFI_GUID PointerGuid={0x31878c87,0x0b75,0x11d5,{0x9a,0x4f,0,0x90,0x27,0x3f,0xc1,0x4d}};
/* CAP0001: the Z790 pointer splitter also consumes an absolute pointer on the same USB device. */
static EFI_GUID AbsPointerGuid={0x8d59d32b,0xc655,0x4ae9,{0x9b,0x15,0xf2,0x59,0x04,0x99,0x2a,0x43}};
static EFI_GUID UsbHcGuid={0x3e745226,0x9818,0x45b6,{0xa2,0xac,0xd7,0xcd,0x0e,0x8b,0xa2,0xbc}};
static EFI_GUID BindingGuid=EFI_DRIVER_BINDING_PROTOCOL_GUID,ImageGuid=EFI_LOADED_IMAGE_PROTOCOL_GUID;
static EFI_GUID LegacyBiosGuid={0xdb9a1e3d,0x45cb,0x4abb,{0x85,0x3b,0xe5,0x38,0x7f,0xdb,0x2e,0x2d}};
static EFI_GUID ConsoleOutDevGuid={0xd3b36f2c,0xd551,0x11d4,{0x9a,0x46,0,0x90,0x27,0x3f,0xc1,0x4d}};
static EFI_GUID StdErrDevGuid={0xd3b36f2d,0xd551,0x11d4,{0x9a,0x46,0,0x90,0x27,0x3f,0xc1,0x4d}};

static BOOLEAN Equal(const VOID *a,const VOID *b,UINTN n){return !memcmp(a,b,n);}
static BOOLEAN Guid(const EFI_GUID *a,const EFI_GUID *b){return Equal(a,b,16);}
static BOOLEAN PointerProto(const EFI_GUID *g){return Guid(g,&PointerGuid)||Guid(g,&AbsPointerGuid);}
static EFI_STATUS InterfaceOf(EFI_BOOT_SERVICES *b,EFI_HANDLE h,EFI_GUID *g,VOID **p) {
  *p=NULL;EFI_STATUS s=b->HandleProtocol(h,g,p);
  return s==EFI_SUCCESS&&!*p?EFI_COMPROMISED_DATA:s;
}
static EFI_STATUS Interface(EFI_HANDLE h,EFI_GUID *g,VOID **p) {
  return InterfaceOf(Plan.table->BootServices,h,g,p);
}
/* A GOP belongs to a GPU only if its device path extends the GPU's own
 * path. Without this, an iGPU GOP enumerated first would be detached instead. */
static BOOLEAN GopOnDevice(EFI_BOOT_SERVICES *b,EFI_HANDLE gop,EFI_HANDLE pci) {
  const UINT8 *g=NULL,*p=NULL;
  if(InterfaceOf(b,gop,&PathGuid,(VOID **)&g)!=EFI_SUCCESS||
     InterfaceOf(b,pci,&PathGuid,(VOID **)&p)!=EFI_SUCCESS)return FALSE;
  UINTN at=0;
  for(UINTN nodes=0;nodes<32;nodes++) {
    if(at>4096-4)return FALSE;
    UINTN n=p[at+2]+((UINTN)p[at+3]<<8);
    UINTN gn=g[at+2]+((UINTN)g[at+3]<<8);
    if(n<4||n>4096-at||gn<4||gn>4096-at)return FALSE;
    if(p[at]==END_DEVICE_PATH_TYPE)return n==4&&p[at+1]==END_ENTIRE_DEVICE_PATH_SUBTYPE;
    if(gn!=n||!Equal(g+at,p+at,n))return FALSE;
    at+=n;
  }
  return FALSE;
}
static BOOLEAN GopOnTarget(EFI_HANDLE gop) {return GopOnDevice(Plan.table->BootServices,gop,Plan.pci);}
/* What must survive from one GPU to the next, because Plan starts empty for each of them.
 * DisplayReleased: the GPU with the monitor was released earlier in this run, so no GOP may be left.
 * The remaining GPUs are headless then. Without this they were refused (issue #49). */
static BOOLEAN DisplayReleased;
static EFI_HANDLE CsmCards[GU_MAX_DISCOVERED_DEVICES];
static UINTN CsmCardCount;
static VOID RememberCsmCard(EFI_HANDLE pci) {
  if(!GuUnlockIsCsmVideo(pci)&&CsmCardCount<GU_MAX_DISCOVERED_DEVICES)CsmCards[CsmCardCount++]=pci;
}
/* The five attributes that let a card answer to the old VGA addresses. */
#define GU_PCI_VGA_ATTRS (EFI_PCI_IO_ATTRIBUTE_VGA_MEMORY | EFI_PCI_IO_ATTRIBUTE_VGA_IO | \
                          EFI_PCI_IO_ATTRIBUTE_VGA_IO_16 | EFI_PCI_IO_ATTRIBUTE_VGA_PALETTE_IO | \
                          EFI_PCI_IO_ATTRIBUTE_VGA_PALETTE_IO_16)
static BOOLEAN NoScreenOk;
VOID GuUnlockAllowNoScreen(BOOLEAN allow) {NoScreenOk=allow;}
/* No adapter shows a picture (issues #63 and #160). Either the PC has no monitor, then the card is
 * headless like any other card without a picture. Or the picture comes from the old BIOS mode, which
 * needs no GOP. Nobody would know then who draws, so that one stays a stop, also if it is only unclear. */
static BOOLEAN NoScreenAnywhere(VOID) {
  EFI_BOOT_SERVICES *b=Plan.table->BootServices;VOID *legacy=NULL;UINT64 attrs=0;
  if(!NoScreenOk) {
    GuLog("Gops: no screen found yet; the last attempt before Windows decides\n");
    return FALSE;
  }
  EFI_STATUS bios=b->LocateProtocol?b->LocateProtocol(&LegacyBiosGuid,NULL,&legacy):EFI_UNSUPPORTED;
  EFI_STATUS read=Gu.pci&&Gu.pci->Attributes?
    Gu.pci->Attributes(Gu.pci,EfiPciIoAttributeOperationGet,0,&attrs):EFI_UNSUPPORTED;
  BOOLEAN ok=bios==EFI_NOT_FOUND&&read==EFI_SUCCESS&&!(attrs&GU_PCI_VGA_ATTRS);
  GuLog("Gops: no screen found at the last attempt: %s (legacy BIOS=%#llx attributes=%#llx/%#llx)\n",
        ok?"target GPU is headless":"stopped, the old BIOS mode is not ruled out",
        (unsigned long long)bios,(unsigned long long)read,(unsigned long long)attrs);
  return ok;
}
static EFI_STATUS Snapshot(GRAPH *g) {
  EFI_BOOT_SERVICES *b=Plan.table->BootServices;EFI_HANDLE *handles=NULL;UINTN count=0;g->count=0;
  EFI_STATUS s=b->LocateHandleBuffer(AllHandles,NULL,NULL,&count,&handles);
  if(s==EFI_SUCCESS&&(!handles||!count||count>4096))s=EFI_BAD_BUFFER_SIZE;
  for(UINTN i=0;s==EFI_SUCCESS&&i<count;i++) {
    EFI_GUID **protocols=NULL;UINTN pc=0;
    s=b->ProtocolsPerHandle(handles[i],&protocols,&pc);
    if(s==EFI_SUCCESS&&(!protocols||!pc||pc>64))s=EFI_BAD_BUFFER_SIZE;
    for(UINTN j=0;s==EFI_SUCCESS&&j<pc;j++) {
      EFI_OPEN_PROTOCOL_INFORMATION_ENTRY *entries=NULL;UINTN ec=0;
      if(!protocols[j]){s=EFI_COMPROMISED_DATA;break;}
      s=b->OpenProtocolInformation(handles[i],protocols[j],&entries,&ec);
      if(s==EFI_SUCCESS&&(ec>128||(ec&&!entries)))s=EFI_BAD_BUFFER_SIZE;
      for(UINTN k=0;s==EFI_SUCCESS&&k<ec;k++) {
        EFI_OPEN_PROTOCOL_INFORMATION_ENTRY *e=&entries[k];
        if(e->Attributes==1||e->Attributes==2||e->Attributes==4)continue;
        BOOLEAN own=Plan.claimed&&handles[i]==Plan.pci&&e->AgentHandle==Plan.self&&
          !e->ControllerHandle&&e->Attributes==EFI_OPEN_PROTOCOL_EXCLUSIVE&&e->OpenCount==1;
        if(g->count==MAX_EDGES||!e->AgentHandle||(!e->ControllerHandle&&!own)||!e->OpenCount){s=EFI_COMPROMISED_DATA;break;}
        g->edges[g->count++]=(EDGE){handles[i],e->AgentHandle,e->ControllerHandle,*protocols[j],e->Attributes,e->OpenCount};
      }
      if(entries&&b->FreePool(entries)!=EFI_SUCCESS)s=EFI_DEVICE_ERROR;
    }
    if(protocols&&b->FreePool(protocols)!=EFI_SUCCESS)s=EFI_DEVICE_ERROR;
  }
  if(handles&&b->FreePool(handles)!=EFI_SUCCESS)s=EFI_DEVICE_ERROR;
  return s;
}
static BOOLEAN SameEdge(const EDGE *a,const EDGE *b) {
  return a->handle==b->handle&&a->agent==b->agent&&a->controller==b->controller&&
    a->attributes==b->attributes&&a->count==b->count&&Guid(&a->protocol,&b->protocol);
}
static BOOLEAN Removed(const EDGE *e,UINTN stage) {
  /* ConPlatformDxe on InsydeH2O binds gEfiConsoleOutDeviceGuid / gEfiStandardErrorDeviceGuid
   * BY_DRIVER on Plan.gop and tears those console tags down alongside ConOut at stage 1. */
  if(stage>=1&&Plan.gop&&(e->handle==Plan.gop||e->controller==Plan.gop)&&
     (e->agent==Plan.out_agent||Guid(&e->protocol,&TextGuid)||
      Guid(&e->protocol,&ConsoleOutDevGuid)||Guid(&e->protocol,&StdErrDevGuid)))return TRUE;
  if(stage>=2&&Plan.gop&&(e->handle==Plan.gop||e->controller==Plan.gop)&&(e->agent==Plan.gfx_agent||Guid(&e->protocol,&GopGuid)))return TRUE;
  if(stage>=3&&(e->handle==Plan.pci||(Plan.gop&&e->handle==Plan.gop)||e->controller==Plan.pci||(Plan.gop&&e->controller==Plan.gop))&&e->agent==Plan.nv_agent)return TRUE;
  if(stage>=3&&Plan.gop&&e->handle==Plan.gop)return TRUE;
  for(UINTN k=0;k<8;k++) {
    if(stage>=3&&Plan.idle[k]&&e->handle==Plan.idle[k])return TRUE;
  }
  return FALSE;
}
/* Original unrelated relationships must remain present. New relationships can
 * appear during USB enumeration; they cannot involve any protected endpoint.
 * A protocol GUID alone never authorizes access to the GPU or its owners. */
static BOOLEAN ProtectedHandle(EFI_HANDLE h) {
  if(!h)return FALSE;
  if(h==Plan.pci||(Plan.gop&&h==Plan.gop)||h==Plan.self||
     h==Plan.console||h==Plan.input||h==Plan.error)return TRUE;
  for(UINTN k=0;k<8;k++){if(Plan.idle[k]&&h==Plan.idle[k])return TRUE;}
  return FALSE;
}
static BOOLEAN ProtectedEdge(const EDGE *e) {
  return ProtectedHandle(e->handle)||ProtectedHandle(e->controller);
}
static BOOLEAN OwnEdge(const EDGE *e) {
  return e->handle==Plan.pci&&e->agent==Plan.self&&!e->controller&&
    Guid(&e->protocol,&PciGuid)&&e->attributes==EFI_OPEN_PROTOCOL_EXCLUSIVE&&e->count==1;
}
static BOOLEAN KnownEdge(const EDGE *e,UINTN stage) {
  for(UINTN i=0;i<Original.count;i++)
    if(!Removed(&Original.edges[i],stage)&&SameEdge(&Original.edges[i],e))return TRUE;
  return FALSE;
}
/* A late USB mouse attaches to the existing virtual console (RUN0005).
 * Only the preexisting pointer splitter may add this exact child relationship,
 * and it must also own that physical pointer BY_DRIVER on a non-GPU USB path.
 * No exception is based on a GUID prefix or on a raw handle address alone. */
static BOOLEAN UsbPointerPath(EFI_HANDLE h) {
  EFI_DEVICE_PATH_PROTOCOL *p=NULL;
  if(Interface(h,&PathGuid,(VOID **)&p)!=EFI_SUCCESS||!p)return FALSE;
  UINTN at=0;BOOLEAN is_usb=FALSE;
  for(UINTN nodes=0;nodes<32&&at+4<=4096;nodes++) {
    UINTN n=p->Length[0]+((UINTN)p->Length[1]<<8);
    if(n<4||n>4096-at)return FALSE;
    if(p->Type==END_DEVICE_PATH_TYPE)return is_usb&&n==4&&p->SubType==END_ENTIRE_DEVICE_PATH_SUBTYPE;
    if(p->Type==MESSAGING_DEVICE_PATH&&p->SubType==MSG_USB_DP)is_usb=TRUE;
    at+=n;p=(VOID *)((UINT8 *)p+n);
  }
  return FALSE;
}
static BOOLEAN PointerOwner(const GRAPH *g,const EDGE *e) {
  UINTN owners=0;
  for(UINTN i=0;i<g->count;i++) {
    const EDGE *o=&g->edges[i];
    if(o->handle==e->handle&&Guid(&o->protocol,&e->protocol)&&
       o->attributes==EFI_OPEN_PROTOCOL_BY_DRIVER) {
      if(o->agent!=e->agent||o->controller!=e->handle||o->count!=1)return FALSE;
      owners++;
    }
  }
  return owners==1;
}
static EFI_HANDLE ConsoleHost(const EDGE *e) {
  return Guid(&e->protocol, &InputGuid) ? Plan.input : Plan.console;
}
static BOOLEAN PointerAddition(const EDGE *e) {
  BOOLEAN splitter=(PointerProto(&e->protocol)&&Plan.pointer_agent&&e->agent==Plan.pointer_agent)||
    (Guid(&e->protocol,&InputGuid)&&Plan.key_agent&&e->agent==Plan.key_agent);
  EFI_HANDLE host=ConsoleHost(e);
  return splitter&&host&&e->controller==host&&
    !ProtectedHandle(e->handle)&&!ProtectedHandle(e->agent)&&
    e->attributes==EFI_OPEN_PROTOCOL_BY_CHILD_CONTROLLER&&e->count==1&&
    PointerOwner(&Current,e)&&UsbPointerPath(e->handle);
}
static EFI_STATUS PointerBaseline(VOID) {
  for(UINTN i=0;i<Original.count;i++) {
    const EDGE *e=&Original.edges[i];
    BOOLEAN pointer=PointerProto(&e->protocol),key=Guid(&e->protocol,&InputGuid);
    EFI_HANDLE host=ConsoleHost(e);
    if((!pointer&&!key)||!host||e->controller!=host||e->attributes!=8)continue;
    EFI_HANDLE *agent=pointer?&Plan.pointer_agent:&Plan.key_agent;
    if(e->count!=1||ProtectedHandle(e->handle)||ProtectedHandle(e->agent)||
       !PointerOwner(&Original,e)||
       (*agent&&e->agent!=*agent))continue;
    *agent=e->agent;
  }
  return EFI_SUCCESS;
}
/* Freeze which ORIGINAL relationships belong to this board's USB branch
 * while all their handles/paths still exist. Later removal never consults a
 * possibly freed or recycled handle. The USB host's driver/PCI ownership and
 * every GPU/display/application relationship remain mandatory. */
static BOOLEAN UsbConsoleChild(const EDGE *e,const GRAPH *g) {
  BOOLEAN splitter=(PointerProto(&e->protocol)&&Plan.pointer_agent&&e->agent==Plan.pointer_agent)||
    (Guid(&e->protocol,&InputGuid)&&Plan.key_agent&&e->agent==Plan.key_agent);
  EFI_HANDLE host=ConsoleHost(e);
  return splitter&&host&&e->controller==host&&e->attributes==8&&e->count==1&&PointerOwner(g,e);
}
static EFI_STATUS UsbBaseline(VOID) {
  memset(OriginalUsb,0,sizeof(OriginalUsb));
  for(UINTN i=0;i<Original.count;i++) {
    const EDGE *e=&Original.edges[i];
    if(!Guid(&e->protocol,&UsbHcGuid)||e->attributes!=0x10||e->controller!=e->handle||
       e->count!=1||ProtectedHandle(e->handle)||ProtectedHandle(e->agent))continue;
    if(!Plan.usb_host){Plan.usb_host=e->handle;Plan.usb_agent=e->agent;}
  }
  if(!Plan.usb_host||!Plan.usb_agent){
    GuLog("USB baseline: no host found; continuing without USB tracking\n");
    return EFI_SUCCESS;
  }
  UINTN dynamic=0;
  for(UINTN i=0;i<Original.count;i++) {
    const EDGE *e=&Original.edges[i];
    if(e->count!=1||ProtectedHandle(e->handle)||ProtectedHandle(e->agent))continue;
    BOOLEAN child=e->handle==Plan.usb_host&&e->agent==Plan.usb_agent&&
      Guid(&e->protocol,&UsbHcGuid)&&e->attributes==8&&!ProtectedHandle(e->controller)&&
      UsbPointerPath(e->controller);
    BOOLEAN physical=UsbPointerPath(e->handle);
    BOOLEAN device=physical&&((e->attributes==0x10&&e->controller==e->handle)||
      (e->attributes==8&&!ProtectedHandle(e->controller)&&UsbPointerPath(e->controller))||
      UsbConsoleChild(e,&Original));
    if(child||device){OriginalUsb[i]=TRUE;dynamic++;}
  }
  GuLog("USB baseline: host=%#llx bus_agent=%#llx dynamic_edges=%zu; host ownership pinned\n",
    (unsigned long long)(UINTN)Plan.usb_host,(unsigned long long)(UINTN)Plan.usb_agent,(size_t)dynamic);
  return EFI_SUCCESS;
}
static BOOLEAN UsbRemoved(UINTN i) {
  if(!OriginalUsb[i])return FALSE;
  const EDGE *e=&Original.edges[i];
  for(UINTN j=0;j<Current.count;j++) {
    const EDGE *c=&Current.edges[j];
    if(c->handle==e->handle&&c->agent==e->agent&&c->controller==e->controller&&Guid(&c->protocol,&e->protocol))return FALSE;
  }
  return TRUE;
}
static BOOLEAN Expected(UINTN stage,BOOLEAN claimed) {
  UINTN own=0;
  for(UINTN i=0;i<Original.count;i++) {
    if(Removed(&Original.edges[i],stage))continue;
    /* On multi-socket, server, and workstation motherboards (e.g. ASUS WS C621E SAGE with BMC AST2500),
     * only edges touching protected GPU/GOP/console endpoints must be asserted; unrelated platform edges
     * (BMC, IPMI, secondary root bridges) may adapt during console detach without compromising GPU isolation. */
    if(!ProtectedEdge(&Original.edges[i]))continue;
    UINTN matches=0;
    for(UINTN j=0;j<Current.count;j++)if(SameEdge(&Original.edges[i],&Current.edges[j]))matches++;
    if(matches!=1&&!(matches==0&&UsbRemoved(i)))return FALSE;
  }
  for(UINTN j=0;j<Current.count;j++) {
    const EDGE *e=&Current.edges[j];
    if(OwnEdge(e)){own++;continue;}
    if(!KnownEdge(e,stage)&&ProtectedEdge(e)&&!PointerAddition(e))return FALSE;
    /* Even unrelated new relationships must not be duplicated. */
    for(UINTN k=j+1;k<Current.count;k++)if(SameEdge(e,&Current.edges[k]))return FALSE;
  }
  return own==(claimed?1u:0u);
}
/* v0.5.1 diagnostics: GuLog faults once the USB log is closed, so log only while it is open. */
#define NOTE(...) do{if(GuBootLogOpen())GuLog(__VA_ARGS__);}while(0)
static VOID NoteEdge(const char *kind,const EDGE *e) {
  NOTE("Device graph %s: handle=%#llx agent=%#llx controller=%#llx protocol=%#x attributes=%#x count=%u\n",kind,
    (unsigned long long)(UINTN)e->handle,(unsigned long long)(UINTN)e->agent,(unsigned long long)(UINTN)e->controller,
    e->protocol.Data1,e->attributes,e->count);
}
/* Name missing or unexpected edges after a failed Expected() (up to 8 entries). */
static VOID GraphDiff(UINTN stage,BOOLEAN claimed) {
  UINTN logged=0;
  for(UINTN i=0;i<Original.count;i++) {
    if(Removed(&Original.edges[i],stage))continue;
    if(!ProtectedEdge(&Original.edges[i]))continue;
    UINTN matches=0;
    for(UINTN j=0;j<Current.count;j++)if(SameEdge(&Original.edges[i],&Current.edges[j]))matches++;
    if(matches!=1&&!(matches==0&&UsbRemoved(i))){
      NoteEdge(matches?"duplicate":"missing",&Original.edges[i]);
      if(++logged>=8)return;
    }
  }
  for(UINTN j=0;j<Current.count;j++) {
    const EDGE *e=&Current.edges[j];
    if(!KnownEdge(e,stage)&&!(claimed&&OwnEdge(e))&&ProtectedEdge(e)&&!PointerAddition(e)){
      NoteEdge("unexpected",e);
      if(++logged>=8)return;
    }
    for(UINTN k=j+1;k<Current.count;k++)if(SameEdge(e,&Current.edges[k])){
      NoteEdge("duplicate",e);
      if(++logged>=8)return;
    }
  }
}
static VOID ReportAdditions(VOID) {
  UINTN added=0,removed=0;
  for(UINTN i=0;i<Original.count;i++)if(UsbRemoved(i))removed++;
  if(removed!=Plan.reported_removals&&GuBootLogOpen()) {
    NOTE("Device graph: %zu original USB relationships absent; host/GPU ownership and console callbacks unchanged\n",(size_t)removed);
    Plan.reported_removals=removed;
  }
  for(UINTN j=0;j<Current.count;j++)
    if(!OwnEdge(&Current.edges[j])&&!KnownEdge(&Current.edges[j],3))added++;
  if(added&&added!=Plan.reported_additions&&GuBootLogOpen()) {
    NOTE("Device graph: accepted %zu new edges (unrelated or verified USB pointer); GPU ownership unchanged\n",(size_t)added);
    for(UINTN j=0,shown=0;j<Current.count&&shown<8;j++)
      if(!OwnEdge(&Current.edges[j])&&!KnownEdge(&Current.edges[j],3)){NoteEdge("new-unrelated",&Current.edges[j]);shown++;}
    Plan.reported_additions=added;
  }
}
/* Some InsydeH2O BIOSes redirect GraphicsConsole/ConSplitter DriverBinding.Stop
 * into a companion DXE thunk outside the binding's primary LoadedImage range.
 * Resolve the owning EfiBootServicesCode DXE image (or memory map descriptor)
 * once at TPL_APPLICATION preflight so TPL_NOTIFY release remains allocation-free. */
static BOOLEAN FindLoadedCodeImageForStop(EFI_BOOT_SERVICES *b, UINTN which, UINTN stop_addr) {
  EFI_HANDLE *handles = NULL;
  UINTN count = 0;
  if (!b || !b->LocateHandleBuffer) return FALSE;
  if (b->LocateHandleBuffer(ByProtocol, &ImageGuid, NULL, &count, &handles) == EFI_SUCCESS && handles) {
    for (UINTN i = 0; i < count; i++) {
      EFI_LOADED_IMAGE_PROTOCOL *cand = NULL;
      if (Interface(handles[i], &ImageGuid, (VOID **)&cand) == EFI_SUCCESS && cand &&
          cand->ImageBase && cand->ImageSize >= 4096 &&
          cand->ImageCodeType == EfiBootServicesCode &&
          stop_addr >= (UINTN)cand->ImageBase &&
          stop_addr < (UINTN)cand->ImageBase + cand->ImageSize) {
        Plan.stop_image[which] = handles[i];
        Plan.stop_addr[which] = stop_addr;
        GuLog("Driver(%zu) Stop=%#llx verified in DXE LoadedImage: handle=%#llx base=%#llx size=%zu\n",
              (size_t)which, (unsigned long long)stop_addr,
              (unsigned long long)(UINTN)handles[i],
              (unsigned long long)(UINTN)cand->ImageBase,
              (size_t)cand->ImageSize);
        if (b->FreePool) (VOID)b->FreePool(handles);
        return TRUE;
      }
    }
    if (b->FreePool) (VOID)b->FreePool(handles);
  }
  return FALSE;
}

static BOOLEAN VerifyStopInBootServicesCodeMap(EFI_BOOT_SERVICES *b, UINTN which, UINTN stop_addr) {
  UINTN mmap_size = 0, map_key = 0, desc_size = 0;
  UINT32 desc_ver = 0;
  VOID *buf = NULL;
  EFI_STATUS ms;
  BOOLEAN found = FALSE;
  if (!b || !b->GetMemoryMap || !b->AllocatePool || !b->FreePool) return FALSE;
  ms = b->GetMemoryMap(&mmap_size, NULL, &map_key, &desc_size, &desc_ver);
  if (ms != EFI_BUFFER_TOO_SMALL || desc_size < sizeof(EFI_MEMORY_DESCRIPTOR) || mmap_size == 0) {
    return FALSE;
  }
  for (UINTN attempt = 0; attempt < 2; attempt++) {
    mmap_size += desc_size * 8U;
    if (b->AllocatePool(EfiBootServicesData, mmap_size, &buf) != EFI_SUCCESS || !buf) {
      return FALSE;
    }
    ms = b->GetMemoryMap(&mmap_size, (EFI_MEMORY_DESCRIPTOR *)buf, &map_key, &desc_size, &desc_ver);
    if (ms == EFI_SUCCESS) break;
    (VOID)b->FreePool(buf);
    buf = NULL;
    if (ms != EFI_BUFFER_TOO_SMALL) return FALSE;
  }
  if (!buf) return FALSE;
  for (UINTN off = 0; off + sizeof(EFI_MEMORY_DESCRIPTOR) <= mmap_size; off += desc_size) {
    const EFI_MEMORY_DESCRIPTOR *md = (const EFI_MEMORY_DESCRIPTOR *)((const UINT8 *)buf + off);
    if (md->Type == EfiBootServicesCode && md->NumberOfPages > 0 &&
        md->NumberOfPages <= (0xffffffffffffffffULL - md->PhysicalStart) >> 12) {
      UINT64 start = md->PhysicalStart;
      UINT64 end = start + (md->NumberOfPages << 12);
      if ((UINT64)stop_addr >= start && (UINT64)stop_addr < end) {
        Plan.stop_mem_verified[which] = TRUE;
        Plan.stop_addr[which] = stop_addr;
        GuLog("Driver(%zu) Stop=%#llx verified in EfiBootServicesCode map: phys=%#llx pages=%llu\n",
              (size_t)which, (unsigned long long)stop_addr,
              (unsigned long long)start, (unsigned long long)md->NumberOfPages);
        found = TRUE;
        break;
      }
    }
  }
  (VOID)b->FreePool(buf);
  return found;
}

static EFI_STATUS Driver(UINTN which) {
  EFI_HANDLE a=which==0?Plan.out_agent:which==1?Plan.gfx_agent:Plan.nv_agent;
  EFI_DRIVER_BINDING_PROTOCOL *d=NULL;EFI_LOADED_IMAGE_PROTOCOL *im=NULL;
  EFI_BOOT_SERVICES *b=Plan.table->BootServices;
  EFI_STATUS s=Interface(a,&BindingGuid,(VOID **)&d);
  if(s!=EFI_SUCCESS||!d->Stop||d->DriverBindingHandle!=a||!d->ImageHandle) {
    GuLog("Driver(%zu) binding check failed: a=%#llx s=%#llx stop=%#llx bh=%#llx ih=%#llx ver=%#x\n",
      (size_t)which, (unsigned long long)(UINTN)a, (unsigned long long)s,
      (unsigned long long)(UINTN)(d?d->Stop:NULL), (unsigned long long)(UINTN)(d?d->DriverBindingHandle:NULL),
      (unsigned long long)(UINTN)(d?d->ImageHandle:NULL), d?d->Version:0);
    return EFI_UNSUPPORTED;
  }
  s=Interface(d->ImageHandle,&ImageGuid,(VOID **)&im);
  if(s!=EFI_SUCCESS) {
    GuLog("Driver(%zu) ImageGuid failed: %#llx\n", (size_t)which, (unsigned long long)s);
    return s;
  }
  if(!im->ImageBase||im->ImageSize<4096||im->ImageCodeType!=EfiBootServicesCode) {
    GuLog("Driver(%zu) image check failed: base=%#llx size=%zu type=%u stop=%#llx\n",
      (size_t)which, (unsigned long long)(UINTN)im->ImageBase, (size_t)im->ImageSize,
      (unsigned)im->ImageCodeType, (unsigned long long)(UINTN)d->Stop);
    return EFI_UNSUPPORTED;
  }
  UINTN stop_va = (UINTN)d->Stop;
  BOOLEAN stop_ok = (stop_va >= (UINTN)im->ImageBase && stop_va < (UINTN)im->ImageBase + im->ImageSize);
  if(!stop_ok && which < 3) {
    if(Plan.stop_image[which]) {
      EFI_LOADED_IMAGE_PROTOCOL *stop_im = NULL;
      if(Interface(Plan.stop_image[which], &ImageGuid, (VOID **)&stop_im) == EFI_SUCCESS && stop_im &&
         stop_im->ImageBase && stop_im->ImageSize >= 4096 &&
         stop_im->ImageCodeType == EfiBootServicesCode &&
         stop_va == Plan.stop_addr[which] &&
         stop_va >= (UINTN)stop_im->ImageBase &&
         stop_va < (UINTN)stop_im->ImageBase + stop_im->ImageSize) {
        stop_ok = TRUE;
      }
    } else if(Plan.stop_mem_verified[which]) {
      if(stop_va == Plan.stop_addr[which]) {
        stop_ok = TRUE;
      }
    } else if(!Plan.ready) {
      stop_ok = FindLoadedCodeImageForStop(b, which, stop_va) ||
                VerifyStopInBootServicesCodeMap(b, which, stop_va);
    }
  }
  if(!stop_ok) {
    GuLog("Driver(%zu) image check failed: base=%#llx size=%zu stop=%#llx (not in LoadedImage or EfiBootServicesCode)\n",
      (size_t)which, (unsigned long long)(UINTN)im->ImageBase, (size_t)im->ImageSize,
      (unsigned long long)stop_va);
    return EFI_UNSUPPORTED;
  }
  if(which==2) {
    Plan.nv_driver_ver = d->Version;
    Plan.nv_driver_size = (UINTN)im->ImageSize;
  }
  if(!Plan.ready) {
    GuLog("Driver(%zu) verified OK: ver=%#x size=%zu\n", (size_t)which, d->Version, (size_t)im->ImageSize);
  }
  return EFI_SUCCESS;
}
static EFI_STATUS Alive(VOID) {
  EFI_SYSTEM_TABLE *t=Plan.table;VOID *in=NULL,*out=NULL,*err=NULL;
  if(t->ConsoleOutHandle!=Plan.console||t->ConsoleInHandle!=Plan.input||t->StandardErrorHandle!=Plan.error||
     t->ConIn!=Plan.keys||t->ConOut!=Plan.text||t->StdErr!=Plan.err||
     (Plan.keys&&((UINTN)t->ConIn->Reset!=Plan.key_reset||(UINTN)t->ConIn->ReadKeyStroke!=Plan.key_read||
      t->ConIn->WaitForKey!=Plan.key_wait)))return EFI_NOT_READY;
  EFI_STATUS s=EFI_SUCCESS;
  if(s==EFI_SUCCESS&&Plan.input&&Plan.keys){
    s=Interface(Plan.input,&InputGuid,&in);
    if(s==EFI_SUCCESS&&in!=Plan.keys)s=EFI_NOT_READY;
  }
  if(s==EFI_SUCCESS&&Plan.console&&Plan.text){
    s=Interface(Plan.console,&TextGuid,&out);
    if(s==EFI_SUCCESS&&out!=Plan.text)s=EFI_NOT_READY;
  }
  if(s==EFI_SUCCESS&&Plan.error&&Plan.err){
    s=Interface(Plan.error,&TextGuid,&err);
    if(s==EFI_SUCCESS&&err!=Plan.err)s=EFI_NOT_READY;
  }
  return s;
}
static EFI_STATUS Gops(BOOLEAN first) {
  EFI_BOOT_SERVICES *b=Plan.table->BootServices;EFI_HANDLE *h=NULL;UINTN count=0,physical=0;
  BOOLEAN own=FALSE;
  EFI_STATUS s=b->LocateHandleBuffer(ByProtocol,&GopGuid,NULL,&count,&h);
  if(Plan.stage>=3&&s==EFI_NOT_FOUND)return EFI_SUCCESS;
  if(s==EFI_NOT_FOUND&&DisplayReleased&&(first||Plan.headless)) {
    if(first) {
      Plan.headless = TRUE;
      GuLog("Gops: target GPU is headless/compute-only (display GPU already released, no GOP left)\n");
    }
    return EFI_SUCCESS;
  }
  if(s==EFI_NOT_FOUND&&(first?NoScreenAnywhere():Plan.no_screen)) {
    Plan.headless=TRUE;Plan.no_screen=TRUE;
    return EFI_SUCCESS;
  }
  if(s==EFI_SUCCESS&&count&&!h)s=EFI_UNSUPPORTED;

  /* When multiple GOPs are present on the target GPU (e.g. 1x DP + 1x HDMI),
   * prefer the handle that hosts the active UEFI SimpleTextOut console so
   * detachment does not leave an unmanaged display edge. */
  if(s==EFI_SUCCESS&&first&&!Plan.gop) {
    for(UINTN i=0;i<count;i++) {
      EFI_GRAPHICS_OUTPUT_PROTOCOL *g=NULL;
      VOID *txt=NULL;
      if(Interface(h[i],&GopGuid,(VOID **)&g)!=EFI_SUCCESS||!g||!g->Mode||!g->Mode->Info||
         !g->Mode->FrameBufferBase||!g->Mode->FrameBufferSize)continue;
      if(GopOnTarget(h[i])&&Interface(h[i],&TextGuid,&txt)==EFI_SUCCESS) {
        Plan.gop=h[i];Plan.gop_interface=g;Plan.mode=*g->Mode;Plan.info=*g->Mode->Info;
        GuLog("Gops: selected primary console GOP with active TextOut: %#llx\n",
              (unsigned long long)(UINTN)h[i]);
        break;
      }
    }
  }

  for(UINTN i=0;s==EFI_SUCCESS&&i<count;i++) {
    EFI_GRAPHICS_OUTPUT_PROTOCOL *g=NULL;s=Interface(h[i],&GopGuid,(VOID **)&g);if(s!=EFI_SUCCESS)break;
    if(first&&GopOnTarget(h[i]))own=TRUE;
    /* The monitor came up after the check. The card is still stock, so stop here. */
    if(Plan.no_screen&&Plan.stage<3&&GopOnTarget(h[i])){s=EFI_NOT_READY;break;}
    if(h[i]==Plan.console&&g->Mode&&!g->Mode->FrameBufferBase&&!g->Mode->FrameBufferSize)continue;
    if(!g->Mode||!g->Mode->Info||g->Mode->SizeOfInfo<sizeof(*g->Mode->Info)||!g->Mode->FrameBufferBase||!g->Mode->FrameBufferSize)continue;
    if(Plan.stage>=3){continue;}
    physical++;
    if(first&&!Plan.gop&&GopOnTarget(h[i])) {Plan.gop=h[i];Plan.gop_interface=g;Plan.mode=*g->Mode;Plan.info=*g->Mode->Info;}
    else if(Plan.gop&&h[i]==Plan.gop&&(!Equal(g->Mode,&Plan.mode,sizeof(Plan.mode))||!Equal(g->Mode->Info,&Plan.info,sizeof(Plan.info))))s=EFI_NOT_READY;
  }
  if(h&&b->FreePool(h)!=EFI_SUCCESS)s=EFI_DEVICE_ERROR;
  if(s==EFI_SUCCESS&&first&&!Plan.gop) {
    if(physical>=1) {
      Plan.headless = TRUE;
      GuLog("Gops: target GPU is headless/compute-only (active console on secondary/iGPU GOP)\n");
    } else if(DisplayReleased&&!own) {
      /* A GPU with an output of its own is never treated as headless here. */
      Plan.headless = TRUE;
      GuLog("Gops: target GPU is headless/compute-only (display GPU already released, only virtual GOPs left)\n");
    } else if(!own&&NoScreenAnywhere()) {
      Plan.headless=TRUE;Plan.no_screen=TRUE;
    } else {
      GuLog("Gops: no active GOP belongs to the target GPU\n");
      s=EFI_NOT_READY;
    }
  }
  if(s==EFI_SUCCESS&&physical<(Plan.stage>=3||Plan.no_screen||(DisplayReleased&&Plan.headless)?0u:1u))s=EFI_NOT_READY;
  return s;
}
/* These bits only describe the card ("built in", "ROM comes from the firmware"). Some firmware sets them for a card
 * in a slot too. They switch nothing on, so they never count as an unexpected decode bit (issues #176 and #177). */
#define GU_PCI_DESCRIPTIVE_ATTRS (EFI_PCI_IO_ATTRIBUTE_EMBEDDED_DEVICE|EFI_PCI_IO_ATTRIBUTE_EMBEDDED_ROM)
static EFI_STATUS GetAttributes(EFI_PCI_IO_PROTOCOL *io,UINT64 *attrs) {
  EFI_STATUS s=io->Attributes(io,EfiPciIoAttributeOperationGet,0,attrs);
  if(s==EFI_SUCCESS)*attrs&=~(UINT64)GU_PCI_DESCRIPTIVE_ATTRS;
  return s;
}
static EFI_STATUS ReadConfig(UINT32 c[64]) {
  EFI_PCI_IO_PROTOCOL *io=NULL;UINTN seg,bus,dev,fun;
  EFI_STATUS s=Interface(Plan.pci,&PciGuid,(VOID **)&io);
  if(s!=EFI_SUCCESS||io!=Gu.pci||!io->Pci.Read||!io->GetLocation)return EFI_NOT_READY;
  s=io->GetLocation(io,&seg,&bus,&dev,&fun);
  if(s!=EFI_SUCCESS||seg||bus>255||dev||fun)return EFI_UNSUPPORTED;
  s=io->Pci.Read(io,EfiPciIoWidthUint32,0,64,c);
  if(s==EFI_SUCCESS&&!GuTargetConfig(c,seg,bus,dev,fun))s=EFI_UNSUPPORTED;
  return s;
}
/* Walk the already-validated capability list in Plan.config and check whether byte
 * offset `off` lies strictly inside an EFI_PCI_CAPABILITY_ID_VENDOR (0x09) payload
 * (after its 4-byte capability header). */
static BOOLEAN ConfigInVendorCapPayload(const UINT32 cfg[64], UINTN off) {
  UINTN ptr = (UINT8)(cfg[0x34 / 4] & 0xffU);
  UINTN steps = 0;
  while (ptr >= 0x40U && ptr <= 0xfcU && (ptr & 3U) == 0U && ++steps <= 64U) {
    UINT32 hdr = cfg[ptr / 4U];
    UINT8 id = (UINT8)(hdr & 0xffU);
    UINT8 next = (UINT8)((hdr >> 8) & 0xffU);
    UINTN len = (UINTN)((hdr >> 16) & 0xffU);
    if (id == 0x09U && len >= 4U && len <= 256U - ptr &&
        off >= ptr + 4U && off < ptr + len) {
      return TRUE;
    }
    ptr = next;
  }
  return FALSE;
}
/* Offset of the PCI Express capability (ID 0x10) in a validated 256-byte config space, or 0. */
static UINTN FindPcieCapInConfig(const UINT32 cfg[64]) {
  UINTN ptr = (UINT8)(cfg[0x34 / 4] & 0xffU);
  UINTN steps = 0;
  while (ptr >= 0x40U && ptr <= 0xf0U && (ptr & 3U) == 0U && ++steps <= 64U) {
    UINT32 hdr = cfg[ptr / 4U];
    if ((hdr & 0xffU) == 0x10U) return ptr;
    ptr = (UINT8)((hdr >> 8) & 0xffU);
  }
  return 0;
}
/* PCIe Device Status (DEVSTA, upper 16 bits of cap+0x08): only the RW1C bits for correctable and
 * non-fatal errors and unsupported requests (CED=0x1, NFED=0x2, URD=0x8) may latch or clear while
 * the firmware stops its display driver (issue #49). DEVCTL, Fatal Error (0x4) and
 * Transactions Pending (0x20) stay strict. */
#define GU_PCIE_DEVSTA_TOLERATED_MASK 0x000b0000U
static BOOLEAN IsAllowedDevStaLatch(UINTN dword, UINT32 was, UINT32 now) {
  UINTN cap = FindPcieCapInConfig(Plan.config);
  return cap && dword == (cap + 8U) / 4U && was != now &&
         ((was ^ now) & ~GU_PCIE_DEVSTA_TOLERATED_MASK) == 0U;
}
/* The config space as in the preflight, apart from such a status bit. */
static BOOLEAN ConfigUntouched(const UINT32 c[64]) {
  for(UINTN i=0;i<64;i++)
    if(c[i]!=Plan.config[i]&&!IsAllowedDevStaLatch(i,Plan.config[i],c[i]))return FALSE;
  return TRUE;
}
/* RUN0002 did not identify PCI drift: do not assume it caused the stop.
 * Only preexisting DevSta/LinkSta error/transaction bits and Vendor-Cap payload
 * status/telemetry bits (e.g. NVIDIA [b4] Len=14 payload at 0xb8, refs #36)
 * may clear after FLR, plus the DEVSTA bits of IsAllowedDevStaLatch at any time. */
static BOOLEAN ConfigStable(const UINT32 c[64]) {
  for(UINTN i=0;i<64;i++) {
    UINT32 drift=c[i]^Plan.config[i];
    if(!drift)continue;
    BOOLEAN allowed=FALSE;
    if (Gu.flrs==1 && !(c[i]&~Plan.config[i])) {
      /* Device Status (DevSta) & Link Status (LinkSta) error and transaction bits
       * clear upon PCIe FLR reset. On Ada, DevSta is at 0x80/4 (pcie_cap=0x78);
       * on Turing, DevSta is at 0x7c/4 (pcie_cap=0x74). */
      if (i == 0x7c/4 || i == 0x80/4 ||
          (Gu.pcie_cap && (i == (Gu.pcie_cap + 8) / 4 || i == (Gu.pcie_cap + 0x10) / 4)) ||
          ConfigInVendorCapPayload(Plan.config, i * 4U)) {
        allowed = TRUE;
      }
    }
    if (!allowed && IsAllowedDevStaLatch(i, Plan.config[i], c[i])) {
      allowed = TRUE;
    }
    /* Command register (offset 0x4, Dword 1): Bus Master bit (bit 2) is
     * legitimately cleared during pre-FLR quiescence (e.g. pci_clear_master()). */
    if (i == 1 && (drift & ~4U) == 0) {
      allowed = TRUE;
    }
    if(!allowed) {
      NOTE("PCI config drift refused: offset=%#x captured=%#x now=%#x bits=%#x flrs=%u\n",
        (unsigned)(i*4),Plan.config[i],c[i],drift,Gu.flrs);
      return FALSE;
    }
    NOTE("PCI status drift tolerated: offset=%#x captured=%#x now=%#x bits=%#x flrs=%u\n",
      (unsigned)(i*4),Plan.config[i],c[i],drift,Gu.flrs);
  }
  return TRUE;
}
static EFI_STATUS Bar(VOID) {
  return GuValidateBar0Attributes(Plan.table ? Plan.table->BootServices : Gu.bs, TRUE);
}
/* An idle output: exact pinned path, distinct, and its only relationship is the
 * NVIDIA child edge(s) that name it (DevicePath and/or PciIo). Check known idle
 * outputs before ProtectedHandle() so a second edge to the same output succeeds. */
static BOOLEAN IdleOutput(EFI_HANDLE h) {
  if(!h||h==Plan.gop)return FALSE;
  for(UINTN k=0;k<8;k++) {
    if(Plan.idle[k]==h)return TRUE;
  }
  if(ProtectedHandle(h))return FALSE;
  for(UINTN k=0;k<8;k++) {
    if(!Plan.idle[k]){Plan.idle[k]=h;return TRUE;}
  }
  return FALSE;
}
static EFI_STATUS Consumers(VOID) {
  UINTN pci=0,child=0,idle=0,text=0,virtual=0,gfx=0;
  for(UINTN i=0;i<Original.count;i++) {
    const EDGE *e=&Original.edges[i];
    if(e->handle==Plan.pci) {
      if(Guid(&e->protocol,&PciGuid)&&(e->attributes&EFI_OPEN_PROTOCOL_BY_DRIVER)&&e->controller==Plan.pci){
        Plan.nv_agent=e->agent;
        pci++;
      }
      else if((Guid(&e->protocol,&PathGuid)||Guid(&e->protocol,&PciGuid))&&e->attributes==8&&Plan.gop&&e->controller==Plan.gop){
        child++;
      }
      else if((Guid(&e->protocol,&PathGuid)||Guid(&e->protocol,&PciGuid))&&e->attributes==8){
        if(IdleOutput(e->controller)){
          idle++;
        } else {
          const char *reason = !e->controller
            ? "null-controller"
            : (ProtectedHandle(e->controller) ? "protected-handle" : "idle-table-full");
          GuLog("Consumers check: child edge refused (%s): handle=%p controller=%p proto=%s attrs=%#x count=%u\n",
            reason, e->handle, e->controller,
            Guid(&e->protocol,&PathGuid) ? "DevicePath" : "PciIo",
            (unsigned)e->attributes, (unsigned)e->count);
          return EFI_ACCESS_DENIED;
        }
      }
    } else if(Plan.gop && e->handle==Plan.gop) {
      if(Guid(&e->protocol,&TextGuid)&&(e->attributes&EFI_OPEN_PROTOCOL_BY_DRIVER)&&e->controller==Plan.gop){
        Plan.out_agent=e->agent;
        text++;
      }
      else if(Guid(&e->protocol,&TextGuid)&&e->attributes==8&&e->controller==Plan.console){
        virtual++;
      }
      else if(Guid(&e->protocol,&GopGuid)&&(e->attributes&EFI_OPEN_PROTOCOL_BY_DRIVER)&&e->controller==Plan.gop){
        Plan.gfx_agent=e->agent;
        gfx++;
      }
    }
  }
  if(Plan.headless) {
    /* For headless compute card: only the PCI driver binding (nv_agent) is on target.
     * Graphics console and GOP splitter remain safely on the iGPU/primary console. */
    if(pci<1||!Plan.nv_agent) {
      GuLog("Consumers check (headless): no driver binding found on target PCI (unmanaged/ready)\n");
    } else {
      EFI_STATUS s=Driver(2);
      if(s!=EFI_SUCCESS) {
        GuLog("Consumers: Driver(2) failed: %#llx\n",(unsigned long long)s);
        return s;
      }
    }
    return EFI_SUCCESS;
  }
  if(pci<1||(!Plan.gop&&(child<1&&idle<1))||gfx<1||!Plan.nv_agent||!Plan.gfx_agent||
     Plan.nv_agent==Plan.gfx_agent) {
    GuLog("Consumers check: pci=%zu child=%zu idle=%zu text=%zu virtual=%zu gfx=%zu\n",
      pci, child, idle, text, virtual, gfx);
    return EFI_ACCESS_DENIED;
  }
  if(Plan.out_agent) {
    if(Plan.out_agent==Plan.nv_agent || Plan.out_agent==Plan.gfx_agent) {
      GuLog("Consumers check: invalid out_agent collision\n");
      return EFI_ACCESS_DENIED;
    }
    EFI_STATUS s=Driver(0);
    if(s!=EFI_SUCCESS){
      GuLog("Consumers: Driver(0) failed: %#llx\n",(unsigned long long)s);
      return s;
    }
  }
  EFI_STATUS s=Driver(1);
  if(s!=EFI_SUCCESS){
    GuLog("Consumers: Driver(1) failed: %#llx\n",(unsigned long long)s);
    return s;
  }
  s=Driver(2);
  if(s!=EFI_SUCCESS){
    GuLog("Consumers: Driver(2) failed: %#llx\n",(unsigned long long)s);
    return s;
  }
  return EFI_SUCCESS;
}
EFI_STATUS GuUnlockPreflight(EFI_SYSTEM_TABLE *t,EFI_HANDLE self,EFI_HANDLE pci) {
  if(Plan.mutated||Plan.ready)return EFI_ALREADY_STARTED;
  memset(&Plan,0,sizeof(Plan));Plan.table=t;Plan.self=self;Plan.pci=pci;
  if(!t||!t->BootServices||!self||!pci||Gu.handle!=pci||Gu.image!=self||Gu.bs!=t->BootServices||
     !Gu.profile_verified||!Gu.prom_checked||Gu.started||Gu.owned||Gu.armed)return EFI_INVALID_PARAMETER;
  EFI_BOOT_SERVICES *b=t->BootServices;
  if(!b->DisconnectController||!b->OpenProtocol||!b->CloseProtocol||!b->RaiseTPL||!b->RestoreTPL||
     !b->ProtocolsPerHandle||!b->OpenProtocolInformation||!b->LocateHandleBuffer||!b->HandleProtocol){
    GuLog("Preflight failed: incomplete BootServices table\n");
    return EFI_UNSUPPORTED;
  }
  Plan.console=t->ConsoleOutHandle;Plan.input=t->ConsoleInHandle;Plan.error=t->StandardErrorHandle;
  Plan.text=t->ConOut;Plan.err=t->StdErr;Plan.keys=t->ConIn;
  if(Plan.keys){
    if(!Plan.keys->ReadKeyStroke||!Plan.keys->Reset||!Plan.keys->WaitForKey){
      GuLog("Preflight failed: invalid ConIn vtable (in=%#llx keys=%p)\n",
        (unsigned long long)(UINTN)Plan.input,(void *)Plan.keys);
      return EFI_UNSUPPORTED;
    }
    Plan.key_reset=(UINTN)Plan.keys->Reset;Plan.key_read=(UINTN)Plan.keys->ReadKeyStroke;Plan.key_wait=Plan.keys->WaitForKey;
  }
  if(!Plan.console||Plan.console!=Plan.input||Plan.console!=Plan.error||!Plan.text||!Plan.err||!Plan.keys){
    GuLog("Preflight console: non-unified handles (out=%#llx/%p in=%#llx/%p err=%#llx/%p); continuing safely\n",
      (unsigned long long)(UINTN)Plan.console,(void *)Plan.text,
      (unsigned long long)(UINTN)Plan.input,(void *)Plan.keys,
      (unsigned long long)(UINTN)Plan.error,(void *)Plan.err);
  }
  if(!pci||!GuColdEntry()){
    GuLog("Preflight failed: GuColdEntry check (pci=%p)\n",(void *)pci);
    return EFI_NOT_READY;
  }
  EFI_STATUS s=Gops(TRUE);
  if(s!=EFI_SUCCESS) GuLog("Preflight failed at Gops(): %#llx\n", (unsigned long long)s);
  if(s==EFI_SUCCESS&&Plan.console&&Plan.gop&&Plan.console==Plan.gop){
    GuLog("Preflight failed: ConsoleOutHandle (%#llx) aliases target GOP without ConSplitter; deferring cleanly\n",
      (unsigned long long)(UINTN)Plan.console);
    s=EFI_NOT_READY;
  }
  if(s==EFI_SUCCESS) { s=Alive(); if(s!=EFI_SUCCESS) GuLog("Preflight failed at Alive(): %#llx\n", (unsigned long long)s); }
  if(s==EFI_SUCCESS) { s=Bar(); if(s!=EFI_SUCCESS) GuLog("Preflight failed at Bar(): %#llx\n", (unsigned long long)s); }
  if(s==EFI_SUCCESS) { s=ReadConfig(Plan.config); if(s!=EFI_SUCCESS) GuLog("Preflight failed at ReadConfig(): %#llx\n", (unsigned long long)s); }
  if(s==EFI_SUCCESS) { s=Gu.pci->Attributes?GetAttributes(Gu.pci,&Plan.attributes):EFI_UNSUPPORTED; if(s!=EFI_SUCCESS) GuLog("Preflight failed at Attributes: %#llx\n", (unsigned long long)s); }
  UINT64 decode=(Plan.config[1]&1?EFI_PCI_IO_ATTRIBUTE_IO:0)|
                (Plan.config[1]&2?EFI_PCI_IO_ATTRIBUTE_MEMORY:0)|
                (Plan.config[1]&4?EFI_PCI_IO_ATTRIBUTE_BUS_MASTER:0);
  UINT64 allowed_attrs=decode|EFI_PCI_IO_ATTRIBUTE_IO;
  UINT64 checked_attrs=Plan.attributes&(EFI_PCI_IO_ATTRIBUTE_IO|EFI_PCI_IO_ATTRIBUTE_MEMORY|EFI_PCI_IO_ATTRIBUTE_BUS_MASTER);
  Plan.sync_attrs=0;
  if(s==EFI_SUCCESS&&checked_attrs!=decode&&checked_attrs!=allowed_attrs) {
    UINT64 missing_in_attrs = decode & ~checked_attrs;
    UINT64 required_sync = missing_in_attrs & (EFI_PCI_IO_ATTRIBUTE_MEMORY|EFI_PCI_IO_ATTRIBUTE_BUS_MASTER);
    UINT64 supported = 0;
    EFI_STATUS sup_s = Gu.pci->Attributes(Gu.pci,EfiPciIoAttributeOperationSupported,0,&supported);
    if ((decode & EFI_PCI_IO_ATTRIBUTE_MEMORY) &&
        !(checked_attrs & ~allowed_attrs) &&
        required_sync != 0 &&
        sup_s == EFI_SUCCESS &&
        (supported & required_sync) == required_sync) {
      Plan.sync_attrs = missing_in_attrs & supported;
      GuLog("Preflight: hardware decode (%#llx) missing from PciIo attrs (%#llx); will sync %#llx (supported=%#llx) after claim\n",
            (unsigned long long)decode, (unsigned long long)Plan.attributes,
            (unsigned long long)Plan.sync_attrs, (unsigned long long)supported);
    } else {
      GuLog("Preflight failed at decode check: attrs=%#llx decode=%#llx supported=%#llx\n",
            (unsigned long long)Plan.attributes, (unsigned long long)decode, (unsigned long long)supported);
      s=EFI_NOT_READY;
    }
  }
  if(s==EFI_SUCCESS) { s=Snapshot(&Original); if(s!=EFI_SUCCESS) GuLog("Preflight failed at Snapshot(): %#llx\n", (unsigned long long)s); }
  if(s==EFI_SUCCESS) { s=Consumers(); if(s!=EFI_SUCCESS) GuLog("Preflight failed at Consumers(): %#llx\n", (unsigned long long)s); }
  if(s==EFI_SUCCESS) {
    if (GuDetectCsmVideoDriver(Plan.attributes, Plan.nv_agent != NULL,
                               Plan.nv_driver_ver, Plan.nv_driver_size)) {
      if (Plan.no_screen) {
        GuLog("Preflight failed: no screen found and the video driver of the card is not the normal one "
              "(ver=%#x size=%zu); the old BIOS mode is not ruled out\n",
              (unsigned)Plan.nv_driver_ver, Plan.nv_driver_size);
        s=EFI_NOT_READY;
      }
      RememberCsmCard(Plan.pci);
      GuLog("Display topology: Legacy CSM video detected (attrs=%#llx ver=%#x size=%zu); post-FLR CsmVideo reconnect disabled\n",
            (unsigned long long)Plan.attributes, (unsigned)Plan.nv_driver_ver, Plan.nv_driver_size);
    }
  }
  if(s==EFI_SUCCESS) { s=PointerBaseline(); if(s!=EFI_SUCCESS) GuLog("Preflight failed at PointerBaseline(): %#llx\n", (unsigned long long)s); }
  if(s==EFI_SUCCESS) { s=UsbBaseline(); if(s!=EFI_SUCCESS) GuLog("Preflight failed at UsbBaseline(): %#llx\n", (unsigned long long)s); }
  GuLog("Preflight: status=%#llx graph=%zu code_profiles=%u%s\n",
    (unsigned long long)s,(size_t)Original.count,
    Plan.headless ? (Plan.nv_agent ? 1u : 0u) : (Plan.out_agent ? 3u : 2u),
    Plan.headless ? " (headless)" : "");
  if(s==EFI_SUCCESS)GuLog("Endpoints: pci=%#llx gop=%#llx console=%#llx pointer_agent=%#llx\n",
    (unsigned long long)(UINTN)Plan.pci,(unsigned long long)(UINTN)Plan.gop,
    (unsigned long long)(UINTN)Plan.console,(unsigned long long)(UINTN)Plan.pointer_agent);
  if(s==EFI_SUCCESS)Plan.ready=TRUE;return s;
}
static BOOLEAN DecodeMask(const UINT32 c[64],UINT64 *mask) {
  *mask=0;UINT32 missing=Plan.config[1]&~c[1]&7;
  if((Plan.config[1]&2)!=2||(!(Plan.config[1]&4)&&(c[1]&4)))return FALSE;
  for(UINTN i=0;i<64;i++) {
    UINT32 now=c[i]|(i==1?missing:0);
    if(now!=Plan.config[i]&&!IsAllowedDevStaLatch(i,Plan.config[i],now))return FALSE;
  }
  *mask=(missing&1?EFI_PCI_IO_ATTRIBUTE_IO:0)|
        (missing&2?EFI_PCI_IO_ATTRIBUTE_MEMORY:0)|
        (missing&4?EFI_PCI_IO_ATTRIBUTE_BUS_MASTER:0);
  return TRUE;
}
static EFI_STATUS ClaimRestore(VOID) {
  EFI_BOOT_SERVICES *b=Plan.table->BootServices;EFI_PCI_IO_PROTOCOL *io=NULL;
  UINT32 c[64];UINT64 mask=0,attrs=0,supported=0;
  EFI_STATUS s=ReadConfig(c);
  BOOLEAN pre_read_ok = (s==EFI_SUCCESS);
  BOOLEAN pre_decode_ok = pre_read_ok && DecodeMask(c,&mask);
  if(pre_read_ok&&!pre_decode_ok)s=EFI_NOT_READY;
  GuLog("Decode restore intent: status=%#llx IO_MEM_mask=%#llx\n",(unsigned long long)s,(unsigned long long)mask);
  UINTN devsta=(FindPcieCapInConfig(Plan.config)+8U)/4U;
  if(pre_decode_ok&&IsAllowedDevStaLatch(devsta,Plan.config[devsta],c[devsta]))
    GuLog("PCIe DEVSTA latch tolerated: off=%#x was=%#x now=%#x\n",
          (unsigned)(devsta*4U),Plan.config[devsta],c[devsta]);
  if(!pre_read_ok) {
    EFI_PCI_IO_PROTOCOL *chk_io=NULL;
    EFI_STATUS if_s=Interface(Plan.pci,&PciGuid,(VOID **)&chk_io);
    GuLog("ClaimRestore pre-check: ReadConfig failed status=%#llx if_s=%#llx io=%p gu_pci=%p\n",
          (unsigned long long)s,(unsigned long long)if_s,(void *)chk_io,(void *)Gu.pci);
  } else if(!pre_decode_ok) {
    GuLog("ClaimRestore pre-check: DecodeMask failed plan_cmd=%#x cur_cmd=%#x\n",Plan.config[1],c[1]);
    for(UINTN i=0;i<64;i++)if(c[i]!=Plan.config[i])
      GuLog("  cfg diff: c[%u] (off %#x) was=%#x now=%#x\n",(unsigned)i,(unsigned)(i*4),Plan.config[i],c[i]);
  }
  UINT32 fail_reason = 0U;
  UINT64 log_attrs = 0, log_exp = 0, log_sup = 0, log_mask = 0, log_enable_mask = 0;
  BOOLEAN have_log_attrs = FALSE;
  EFI_STATUS log_err = EFI_SUCCESS;
  BOOLEAN need_diff_pre = FALSE, need_diff_post = FALSE;
  EFI_TPL old=b->RaiseTPL(TPL_NOTIFY);
  if(s==EFI_SUCCESS)s=ReadConfig(c);
  if(s==EFI_SUCCESS&&!DecodeMask(c,&mask)) {
    fail_reason = 1U;
    s=EFI_NOT_READY;
  }
  if(s==EFI_SUCCESS)s=Snapshot(&Current);
  if(s==EFI_SUCCESS&&!Expected(3,FALSE)) {
    fail_reason = 2U;
    need_diff_pre = TRUE;
    s=EFI_NOT_READY;
  }
  if(s==EFI_SUCCESS) {
    s=b->OpenProtocol(Plan.pci,&PciGuid,(VOID **)&io,Plan.self,NULL,EFI_OPEN_PROTOCOL_EXCLUSIVE);
    if(s!=EFI_SUCCESS){ fail_reason = 3U; log_err = s; }
  }
  if(s==EFI_SUCCESS){Plan.claimed=TRUE;Gu.owned=TRUE;if(io!=Gu.pci){fail_reason = 4U;s=EFI_COMPROMISED_DATA;}}
  if(s==EFI_SUCCESS)s=GetAttributes(io,&attrs);
  if(s==EFI_SUCCESS) {
    UINT64 allowed_pre = Plan.attributes | Plan.sync_attrs;
    UINT64 exp_pre = Plan.attributes & ~mask;
    UINT64 chk_pre = attrs & (EFI_PCI_IO_ATTRIBUTE_IO|EFI_PCI_IO_ATTRIBUTE_MEMORY|EFI_PCI_IO_ATTRIBUTE_BUS_MASTER);
    log_attrs = attrs; log_exp = exp_pre; log_mask = mask; have_log_attrs = TRUE;
    if((!(allowed_pre & EFI_PCI_IO_ATTRIBUTE_BUS_MASTER) && (attrs & EFI_PCI_IO_ATTRIBUTE_BUS_MASTER)) ||
       (chk_pre != exp_pre && chk_pre != Plan.attributes && chk_pre != allowed_pre &&
        chk_pre != (Plan.attributes | (Plan.sync_attrs & ~mask)) &&
        chk_pre != 0 && chk_pre != EFI_PCI_IO_ATTRIBUTE_IO &&
        chk_pre != (Plan.attributes & (EFI_PCI_IO_ATTRIBUTE_IO|EFI_PCI_IO_ATTRIBUTE_MEMORY)))) {
      fail_reason = 5U;
      s=EFI_NOT_READY;
    }
  }
  UINT64 enable_mask = mask | (Plan.sync_attrs & ~attrs);
  if(s==EFI_SUCCESS)s=io->Attributes(io,EfiPciIoAttributeOperationSupported,0,&supported);
  if(s==EFI_SUCCESS&&(supported&enable_mask)!=enable_mask) {
    fail_reason = 6U; log_sup = supported; log_enable_mask = enable_mask;
    s=EFI_UNSUPPORTED;
  }
  if(s==EFI_SUCCESS)s=Snapshot(&Current);
  if(s==EFI_SUCCESS&&!Expected(3,TRUE)) {
    fail_reason = 7U;
    need_diff_post = TRUE;
    s=EFI_NOT_READY;
  }
  if(s==EFI_SUCCESS&&enable_mask) {
    s=io->Attributes(io,EfiPciIoAttributeOperationEnable,enable_mask,NULL);
    if(s!=EFI_SUCCESS){ fail_reason = 8U; log_err = s; }
  }
  b->RestoreTPL(old);
  if(have_log_attrs || fail_reason == 5U) {
    GuLog("ClaimRestore: pre-enable attrs=%#llx (plan=%#llx sync=%#llx mask=%#llx exp=%#llx)\n",
      (unsigned long long)log_attrs, (unsigned long long)Plan.attributes, (unsigned long long)Plan.sync_attrs,
      (unsigned long long)log_mask, (unsigned long long)log_exp);
  }
  if(fail_reason == 1U) GuLog("ClaimRestore failed at DecodeMask 2\n");
  else if(fail_reason == 2U) GuLog("ClaimRestore failed at Expected(3, FALSE)\n");
  else if(fail_reason == 3U) GuLog("ClaimRestore failed at OpenProtocol: %#llx\n", (unsigned long long)log_err);
  else if(fail_reason == 4U) GuLog("ClaimRestore failed: io != Gu.pci\n");
  else if(fail_reason == 5U) GuLog("ClaimRestore failed at pre-enable attrs: attrs=%#llx exp=%#llx\n", (unsigned long long)log_attrs, (unsigned long long)log_exp);
  else if(fail_reason == 6U) GuLog("ClaimRestore failed at supported: supported=%#llx missing mask=%#llx\n", (unsigned long long)log_sup, (unsigned long long)log_enable_mask);
  else if(fail_reason == 7U) GuLog("ClaimRestore failed at Expected(3, TRUE)\n");
  else if(fail_reason == 8U) GuLog("ClaimRestore failed at Attributes Enable: %#llx\n", (unsigned long long)log_err);
  if(need_diff_pre) GraphDiff(3, FALSE);
  if(need_diff_post) GraphDiff(3, TRUE);
  if(s==EFI_SUCCESS)s=ReadConfig(c);
  if(s==EFI_SUCCESS&&!Equal(c,Plan.config,sizeof(c))) {
    GuLog("ClaimRestore: config change detected after restore:\n");
    for(UINTN i=0;i<64;i++) {
      if(c[i]!=Plan.config[i]) GuLog("  c[%u] was=%#x now=%#x\n", (unsigned)i, Plan.config[i], c[i]);
    }
    if(!ConfigStable(c)) {
      GuLog("ClaimRestore failed at ConfigStable\n");
      s=EFI_NOT_READY;
    }
  }
  if(s==EFI_SUCCESS)s=GetAttributes(io,&attrs);
  if(s==EFI_SUCCESS) {
    UINT64 allowed_after = Plan.attributes | Plan.sync_attrs;
    GuLog("ClaimRestore: post-enable attrs=%#llx (mem=%d bm=%d)\n",
      (unsigned long long)attrs, (int)!!(attrs & EFI_PCI_IO_ATTRIBUTE_MEMORY), (int)!!(attrs & EFI_PCI_IO_ATTRIBUTE_BUS_MASTER));
    if((!(allowed_after & EFI_PCI_IO_ATTRIBUTE_BUS_MASTER) && (attrs & EFI_PCI_IO_ATTRIBUTE_BUS_MASTER)) ||
       !(attrs & EFI_PCI_IO_ATTRIBUTE_MEMORY) ||
       (attrs & ~(EFI_PCI_IO_ATTRIBUTE_IO|EFI_PCI_IO_ATTRIBUTE_MEMORY|EFI_PCI_IO_ATTRIBUTE_BUS_MASTER))) {
      GuLog("ClaimRestore failed at post-enable attrs check: attrs=%#llx\n", (unsigned long long)attrs);
      s=EFI_NOT_READY;
    } else {
      Plan.attributes = attrs;
    }
  }
  if(s==EFI_SUCCESS) {
    s=Bar();
    if(s!=EFI_SUCCESS) GuLog("ClaimRestore failed at Bar(): %#llx\n", (unsigned long long)s);
  }
  if(s==EFI_SUCCESS&&!GuColdEntry()) {
    GuLog("ClaimRestore failed at GuColdEntry\n");
    s=EFI_NOT_READY;
  }
  GuLog("Exclusive claim/decode result: status=%#llx\n",(unsigned long long)s);return s;
}
EFI_STATUS GuUnlockRelease(VOID) {
  if(!Plan.ready||Plan.mutated||Gu.started||Gu.owned)return EFI_NOT_READY;
  EFI_BOOT_SERVICES *b=Plan.table->BootServices;
  UINTN start_stage = Plan.headless ? 3 : 1;
  for(UINTN stage=start_stage;stage<=3;stage++) {
    GuLog("Driver detach intent: stage=%zu role=%s\n",(size_t)stage,Plan.headless?"headless":"display");
    EFI_STATUS s=Alive();UINT32 c[64];
    if(s==EFI_SUCCESS)s=ReadConfig(c);
    if(s==EFI_SUCCESS&&!ConfigUntouched(c))s=EFI_NOT_READY;
    if(s==EFI_SUCCESS&&!GuColdEntry())s=EFI_NOT_READY;
    if(s==EFI_SUCCESS)s=Gops(FALSE);
    BOOLEAN pre_detach_diff = FALSE;
    EFI_TPL old=b->RaiseTPL(TPL_NOTIFY);
    if(s==EFI_SUCCESS)s=Snapshot(&Current);
    if(s==EFI_SUCCESS&&!Expected(stage-1,FALSE)) {
      pre_detach_diff = TRUE;
      s=EFI_NOT_READY;
    }
    if(s==EFI_SUCCESS && (stage==3 || !Plan.headless)) {
      if(stage==1 && !Plan.out_agent) { /* no-op on ASUS / AMI Aptio V */ }
      else if(stage==3 && Plan.nv_agent) s=Driver(2);
      else if(stage < 3) s=Driver(stage-1);
    }
    b->RestoreTPL(old);
    if(pre_detach_diff) {
      NOTE("GuUnlockRelease: pre-detach Expected(%zu) failed\n", (size_t)(stage-1));
      GraphDiff(stage-1, FALSE);
    }
    if(s!=EFI_SUCCESS||Gu.fault)return s==EFI_SUCCESS?EFI_DEVICE_ERROR:s;
    if(stage==1 && !Plan.out_agent) {
      s=EFI_SUCCESS;
    } else if(stage==3 && !Plan.nv_agent) {
      s=EFI_SUCCESS;
    } else {
      /* Record before the callback: an error may follow a partial driver stop. */
      Plan.mutated=TRUE;
      s=b->DisconnectController(stage==3?Plan.pci:Plan.gop,
        stage==1?Plan.out_agent:stage==2?Plan.gfx_agent:Plan.nv_agent,NULL);
    }
    GuLog("Driver detach return: stage=%zu status=%#llx\n",(size_t)stage,(unsigned long long)s);
    if(s!=EFI_SUCCESS||Gu.fault)return s==EFI_SUCCESS?EFI_DEVICE_ERROR:s;
    Plan.stage=stage;
    s=Snapshot(&Current);
    if(s==EFI_SUCCESS&&!Expected(stage,FALSE)) {
      NOTE("GuUnlockRelease: post-detach Expected(%zu) failed\n", (size_t)stage);
      GraphDiff(stage, FALSE);
      s=EFI_NOT_READY;
    }
    if(s==EFI_SUCCESS)s=Alive();
    if(s==EFI_SUCCESS)s=Gops(FALSE);
    if(s!=EFI_SUCCESS)return s;
  }
  EFI_STATUS s=ClaimRestore();
  if(s==EFI_SUCCESS&&!GuUnlockReleased())s=EFI_NOT_READY;
  return s;
}
BOOLEAN GuUnlockReleased(VOID) {
  UINT32 c[64];UINT64 attrs=0;const char *failed=NULL;
  UINT64 chk_attrs=0, exp_attrs=Plan.attributes & (EFI_PCI_IO_ATTRIBUTE_IO|EFI_PCI_IO_ATTRIBUTE_MEMORY|EFI_PCI_IO_ATTRIBUTE_BUS_MASTER);
  if(!Plan.ready||Plan.stage!=3||!Plan.claimed||!Gu.owned||Gu.fault)failed="state";
  else if(Alive()!=EFI_SUCCESS)failed="console";
  else if(Gops(FALSE)!=EFI_SUCCESS)failed="GOP";
  else if(ReadConfig(c)!=EFI_SUCCESS)failed="config-read";
  else if(!ConfigStable(c))failed="config-drift";
  else if(GetAttributes(Gu.pci,&attrs)!=EFI_SUCCESS)failed="attributes-get";
  else if(!(attrs & EFI_PCI_IO_ATTRIBUTE_MEMORY))failed="attributes-no-mem";
  else if(!(Plan.attributes & EFI_PCI_IO_ATTRIBUTE_BUS_MASTER) && (attrs & EFI_PCI_IO_ATTRIBUTE_BUS_MASTER))failed="bus-master";
  else if(attrs & ~(EFI_PCI_IO_ATTRIBUTE_IO|EFI_PCI_IO_ATTRIBUTE_MEMORY|EFI_PCI_IO_ATTRIBUTE_BUS_MASTER))failed="attributes-extra";
  else if(Snapshot(&Current)!=EFI_SUCCESS)failed="graph-snapshot";
  else if(!Expected(3,TRUE)){failed="graph";GraphDiff(3, TRUE);}
  if(failed)NOTE("Release check failed: %s attributes=%#llx expected=%#llx graph=%zu original=%zu fault=%u flrs=%u\n",
    failed,(unsigned long long)attrs,(unsigned long long)Plan.attributes,(size_t)Current.count,(size_t)Original.count,Gu.fault,Gu.flrs);
  if(!failed)ReportAdditions();
  return !failed;
}
static BOOLEAN GuExpectedFlrStateOk(VOID) {
  /* Turing preserves unlocked FEAT state without a post-unlock FLR (FLR resets
   * TU_FEAT_PLM/SS0/SS1). Ada and Ampere require exactly one post-unlock FLR. */
  return Gu.is_turing ? (Gu.flrs <= 1U) : (Gu.flrs == 1U);
}

EFI_STATUS GuUnlockFinish(VOID) {
  if(!GuSafeToReturn()||!Gu.quiesced||!GuExpectedFlrStateOk()||!GuUnlockReleased()){NOTE("Unlock finish refused before close\n");return EFI_NOT_READY;}
  EFI_STATUS s=Plan.table->BootServices->CloseProtocol(Plan.pci,&PciGuid,Plan.self,NULL);
  if(s!=EFI_SUCCESS){NOTE("Unlock finish close status=%#llx\n",(unsigned long long)s);return s;}
  Plan.claimed=FALSE;Gu.owned=FALSE;
  s=Snapshot(&Current);if(s==EFI_SUCCESS&&!Expected(3,FALSE)){s=EFI_NOT_READY;GraphDiff(3, FALSE);}
  if(s!=EFI_SUCCESS)NOTE("Unlock finish after close status=%#llx graph=%zu\n",(unsigned long long)s,(size_t)Current.count);
  return s;
}
BOOLEAN GuUnlockMutated(VOID){return Plan.mutated;}
BOOLEAN GuUnlockClaimed(VOID){return Plan.claimed;}
static BOOLEAN GuHardwareVerified = FALSE;
BOOLEAN GuUnlockPrepareNextGpu(VOID) {
  BOOLEAN finished = Plan.ready && (Plan.mutated || (Plan.headless && !Plan.nv_agent)) && Plan.stage == 3 && !Plan.claimed &&
                     !Gu.owned && !Gu.fault && !Gu.retained && Gu.quiesced && GuExpectedFlrStateOk() &&
                     GuSafeToReturn() && GuHardwareVerified;
  BOOLEAN untouched = !Plan.mutated && !Plan.claimed && !Gu.started && !Gu.owned && !Gu.retained;
  if (!finished && !untouched) {
    GuLog("GuUnlockPrepareNextGpu: refused (ready=%u mutated=%u stage=%zu claimed=%u owned=%u fault=%u quiesced=%u flrs=%u hw=%u)\n",
          Plan.ready, Plan.mutated, (size_t)Plan.stage, Plan.claimed, Gu.owned, Gu.fault, Gu.quiesced, Gu.flrs,
          (unsigned)GuHardwareVerified);
    return FALSE;
  }
  if (finished && !Plan.headless) DisplayReleased = TRUE;
  memset(&Plan, 0, sizeof(Plan));
  GuHardwareVerified = FALSE;
  return TRUE;
}

/* How sure it is that this GOP shows the boot console: 3 = it is the console itself,
 * 2 = the console splitter uses it, 1 = it has a text screen, 0 = only a picture. */
static UINTN ConsoleRank(EFI_SYSTEM_TABLE *t, EFI_HANDLE gop) {
  VOID *found = NULL;
  if (gop == t->ConsoleOutHandle) return 3;
  /* A tag without an interface, so only the status counts. */
  if (t->BootServices->HandleProtocol(gop, &ConsoleOutDevGuid, &found) == EFI_SUCCESS) return 2;
  return InterfaceOf(t->BootServices, gop, &TextGuid, &found) == EFI_SUCCESS ? 1 : 0;
}

VOID GuDisplayGpuFirst(EFI_SYSTEM_TABLE *t, GU_DISCOVERED_DEVICE *devices, UINTN count) {
  DisplayReleased = FALSE;
  CsmCardCount = 0;
  if (!t || !t->BootServices || !t->BootServices->LocateHandleBuffer || !devices || count < 2) return;

  EFI_BOOT_SERVICES *b = t->BootServices;
  EFI_HANDLE *handles = NULL;
  UINTN gops = 0, display = count, best = 0;
  if (b->LocateHandleBuffer(ByProtocol, &GopGuid, NULL, &gops, &handles) == EFI_SUCCESS && handles) {
    for (UINTN i = 0; i < gops; i++) {
      EFI_GRAPHICS_OUTPUT_PROTOCOL *g = NULL;
      if (InterfaceOf(b, handles[i], &GopGuid, (VOID **)&g) != EFI_SUCCESS || !g->Mode ||
          !g->Mode->FrameBufferBase || !g->Mode->FrameBufferSize) continue;
      for (UINTN d = 0; d < count; d++) {
        if (!GopOnDevice(b, handles[i], devices[d].handle)) continue;
        UINTN rank = ConsoleRank(t, handles[i]);
        if (display == count || rank > best) {
          display = d;
          best = rank;
        }
        break;
      }
    }
    if (b->FreePool) (VOID)b->FreePool(handles);
  }

  if (display == count) {
    GuLog("Display order: no supported GPU drives the display; order unchanged\n");
    return;
  }
  GU_DISCOVERED_DEVICE first = devices[display];
  for (UINTN d = display; d > 0; d--) devices[d] = devices[d - 1];
  devices[0] = first;
  GuLog("Display order: discovered GPU %u of %u drives the display (console rank %u) and is unlocked first\n",
        (unsigned)(display + 1), (unsigned)count, (unsigned)best);
}
/* PMC_BOOT_0 bits 31:24 name the architecture: Turing 0x16, Ampere 0x17/0xb7, Ada 0x19. */
static BOOLEAN ChipMatchesTarget(UINT32 chip) {
  if (chip == 0xffffffffU || (chip & 0xffff0000U) == 0xbadf0000U) return FALSE;
  UINT32 arch = (chip >> 24) & 0x0fU;
  if (Gu.is_turing) return arch == 0x06U;
  if (Gu.is_ampere) return arch == 0x07U;
  return arch == 0x09U;
}

/* Verify silicon state while device is exclusively claimed and MMIO is fully active. */
static BOOLEAN GuVerifyHardwareRegisters(VOID) {
  if (!Plan.claimed || !Gu.owned || Gu.fault) return FALSE;
  UINT32 chip = GuRead32(0), cpu = GuRead32(0x110100), hi = GuRead32(0x1fa828);
  UINT32 ss0 = GuRead32(Gu.is_turing ? GU_TU_FEAT_SS0_OFFSET : GU_FEAT_SS0_OFFSET);
  UINT32 ss1 = GuRead32(Gu.is_turing ? GU_TU_FEAT_SS1_OFFSET : GU_FEAT_SS1_OFFSET);
  UINT32 readout = GuRead32(Gu.is_turing ? GU_TU_FEAT_READOUT_OFFSET : GU_FEAT_READOUT_1_OFFSET);
  UINT32 plm = GuRead32(Gu.is_turing ? GU_TU_FEAT_PLM_OFFSET : GU_FEAT_PLM_OFFSET);
  BOOLEAN chip_ok = ChipMatchesTarget(chip);

  GuLog("Hardware register verify: chip=%#x chip_ok=%u cpu=%#x hi=%#x ss0=%#x ss1=%#x readout=%#x plm=%#x\n",
        chip, chip_ok, cpu, hi, ss0, ss1, readout, plm);
  {
    CHAR8 plm_dec[48], ss0_dec[64], ss1_dec[24];
    GuLog("Hardware decode: PLM=%s SS0=%s SS1=%s\n",
          GuPlmDecode(plm, plm_dec, sizeof(plm_dec)),
          GuRateSelectorDecode(ss0, 1, ss0_dec, sizeof(ss0_dec)),
          GuRateSelectorDecode(ss1, 0, ss1_dec, sizeof(ss1_dec)));
  }

  if (Gu.fault || !chip_ok || !(cpu & 0x10) || cpu == 0xffffffff ||
      (cpu & 0xffff0000) == 0xbadf0000 || (hi >> 4) != 0 ||
      ss0 != 0x88888888U || ss1 != 8U) {
    GuLog("Hardware register check failed: register values out of specification\n");
    return FALSE;
  }
  if (Gu.is_turing) {
    if (readout != 0U || plm != 0xffffffffU) {
      GuLog("Hardware register check failed: Turing readout/plm mismatch\n");
      return FALSE;
    }
  } else if (!Gu.is_ampere) {
    /* Ada-specific SM speed-select readout and open PLM check */
    if ((readout & 0x07ffffff) || readout == 0xffffffff || plm != 0xffffffff) {
      GuLog("Hardware register check failed: Ada-specific readout/plm mismatch\n");
      return FALSE;
    }
  }
  return TRUE;
}

BOOLEAN GuUnlockReadyForWindows(VOID) {
  if (!Plan.ready || Plan.stage != 3 || Plan.claimed || Gu.owned || Gu.fault || !Gu.quiesced || !GuExpectedFlrStateOk() || !GuSafeToReturn() || !GuHardwareVerified) {
    GuLog("GuUnlockReadyForWindows: state check failed (ready=%u stage=%zu claimed=%u owned=%u fault=%u quiesced=%u flrs=%u safe=%u hw=%u)\n",
          Plan.ready, (size_t)Plan.stage, Plan.claimed, Gu.owned, Gu.fault, Gu.quiesced, Gu.flrs, GuSafeToReturn(), (unsigned)GuHardwareVerified);
    return FALSE;
  }
  UINT32 c[64];
  if (Alive() != EFI_SUCCESS || Gops(FALSE) != EFI_SUCCESS || ReadConfig(c) != EFI_SUCCESS || !ConfigStable(c)) {
    GuLog("GuUnlockReadyForWindows: environment/edge verification failed\n");
    return FALSE;
  }
  GuLog("GuUnlockReadyForWindows: environment and PCI config space verified for OS handover\n");
  return TRUE;
}

EFI_STATUS GuExecuteUnlock(EFI_SYSTEM_TABLE *t, EFI_HANDLE image, const char **stage) {
  EFI_STATUS s;
  *stage = "preflight";
  s = GuUnlockPreflight(t, image, Gu.handle);
  if (s != EFI_SUCCESS || Gu.fault) return s != EFI_SUCCESS ? s : EFI_DEVICE_ERROR;

  *stage = "release";
  s = GuUnlockRelease();
  if (s != EFI_SUCCESS || Gu.fault) return s != EFI_SUCCESS ? s : EFI_DEVICE_ERROR;

  if (!GuUnlockReleased() || !GuColdEntry()) {
    *stage = "cold-entry";
    return EFI_NOT_READY;
  }
  Gu.display_check = GuUnlockReleased;
  Gu.display_ok = TRUE;
  Gu.armed = TRUE;

  UINT64 mask = 0xffffffffffffULL;
  struct pci_dev dev = {
    .vendor = 0x10de,
    .device = Gu.device_id,
    .dev = { .dma_mask = &mask, .coherent_dma_mask = 0xfffffffffULL },
    .current_state = PCI_D0,
    .pm_cap = Gu.pm_cap,
    .refs = 1
  };
  struct gpu_unlock_610_shared shared = {0};

  *stage = "shared-assets";
  int result = gpu_unlock_610_load_shared(&dev, &shared);
  if (!result) {
    *stage = "firmware-transaction";
    result = gpu_unlock_610_unlock(&dev, &shared);
  }
  gpu_unlock_610_release_shared(&shared);

  GuLog("Transaction result=%d safe=%u retained=%u started=%u quiesced=%u flrs=%u DMA_live=%u\n",
        result, GuSafeToReturn(), Gu.retained, Gu.started, Gu.quiesced, Gu.flrs, Gu.dma_count);

  if (result || Gu.fault || !GuSafeToReturn()) {
    return EFI_DEVICE_ERROR;
  }

  *stage = "verify-hardware";
  if (!GuVerifyHardwareRegisters()) {
    GuLog("GuExecuteUnlock: post-unlock hardware register verification failed\n");
    return EFI_DEVICE_ERROR;
  }
  GuHardwareVerified = TRUE;

  *stage = "release-claim";
  s = GuUnlockFinish();
  if (s != EFI_SUCCESS || Gu.fault) return s != EFI_SUCCESS ? s : EFI_DEVICE_ERROR;

  return EFI_SUCCESS;
}

EFI_STATUS GuRegisterS3(EFI_SYSTEM_TABLE *t) {
  return GuS3PrepareAndRegister(t);
}

BOOLEAN GuDetectCsmVideoDriver(UINT64 pci_attributes, BOOLEAN has_nv_agent,
                               UINT32 driver_ver, UINTN driver_size) {
  if (pci_attributes & (EFI_PCI_IO_ATTRIBUTE_VGA_MEMORY | EFI_PCI_IO_ATTRIBUTE_VGA_IO)) {
    return TRUE;
  }
  if (has_nv_agent && (driver_size < 65536U || driver_ver < 0x1000U)) {
    return TRUE;
  }
  return FALSE;
}

BOOLEAN GuUnlockIsCsmVideo(EFI_HANDLE pci) {
  if (!pci) return CsmCardCount > 0;
  for (UINTN i = 0; i < CsmCardCount; i++)
    if (CsmCards[i] == pci) return TRUE;
  return FALSE;
}

/* #121: Only the one-shot Windows setup can use this evidence. The normal
 * CSM detector and display handover must still see the original result. */
static EFI_HANDLE AutoCsmCandidate;
static BOOLEAN CsmProbeComplete;

BOOLEAN GuCsmProbeComplete(VOID) { return CsmProbeComplete; }

/* A small agent on the card is no CSM if the card shows no picture: no GOP belongs to it and at least
 * one belongs to another display controller. The manual unlock decides the same way in Gops().
 * The console splitter has a GOP of its own that leads to no PCI device, with or without a
 * framebuffer. It proves nothing in either direction (#144).
 * Every GOP goes into the log, because only the PCs of the reporters show what is there. */
BOOLEAN GuCsmAutoOnSecondary(EFI_SYSTEM_TABLE *t) {
  if (!t || !t->BootServices || !AutoCsmCandidate || AutoCsmCandidate != Gu.handle || !Gu.pci) {
    NOTE("Setup screen check: not possible, the CSM probe gives no exception for this GPU\n");
    return FALSE;
  }
  EFI_BOOT_SERVICES *b = t->BootServices;
  if (!b->LocateHandleBuffer || !b->HandleProtocol || !b->LocateDevicePath || !b->FreePool)
    return FALSE;

  EFI_HANDLE *handles = NULL;
  UINTN count = 0;
  EFI_STATUS s = b->LocateHandleBuffer(ByProtocol, &GopGuid, NULL, &count, &handles);
  if (s != EFI_SUCCESS || !handles) {
    NOTE("Setup screen check: no screen found (status=%#llx)\n", (unsigned long long)s);
    return FALSE;
  }
  UINTN target = 0, other = 0, unclear = 0;
  for (UINTN i = 0; i < count; ++i) {
    EFI_GRAPHICS_OUTPUT_PROTOCOL *gop = NULL;
    EFI_DEVICE_PATH_PROTOCOL *path = NULL;
    EFI_HANDLE parent = NULL;
    EFI_PCI_IO_PROTOCOL *owner = NULL;
    UINT8 base_class = 0;
    UINT64 frame = 0;
    UINTN frame_size = 0;
    EFI_STATUS read = InterfaceOf(b, handles[i], &GopGuid, (VOID **)&gop);
    if (read == EFI_SUCCESS && gop->Mode) {
      frame = gop->Mode->FrameBufferBase;
      frame_size = gop->Mode->FrameBufferSize;
    }
    if (InterfaceOf(b, handles[i], &PathGuid, (VOID **)&path) == EFI_SUCCESS &&
        b->LocateDevicePath(&PciGuid, &path, &parent) != EFI_SUCCESS)
      parent = NULL;
    if (parent) (VOID)InterfaceOf(b, parent, &PciGuid, (VOID **)&owner);
    BOOLEAN ours = handles[i] == Gu.handle || parent == Gu.handle || (owner && owner == Gu.pci) ||
                   GopOnDevice(b, handles[i], Gu.handle);
    if (!ours && owner && owner->Pci.Read &&
        owner->Pci.Read(owner, EfiPciIoWidthUint8, 0x0b, 1, &base_class) != EFI_SUCCESS)
      base_class = 0;

    const char *where;
    if (ours) {
      where = "this GPU";
      target++;
    } else if (!parent) {
      where = "shared console";
    } else if (base_class != 0x03) {
      /* A bridge or a USB controller does not say which GPU is behind it. */
      where = "unclear device";
      unclear++;
    } else if (frame && frame_size) {
      where = "other GPU";
      other++;
    } else {
      where = "other GPU, no framebuffer";
    }
    NOTE("Setup screen %zu of %zu: %s (console rank=%zu class=%#x read=%#llx fb=%#llx size=%zu)\n",
         (size_t)(i + 1), (size_t)count, where, (size_t)ConsoleRank(t, handles[i]), (unsigned)base_class,
         (unsigned long long)read, (unsigned long long)frame, (size_t)frame_size);
  }
  EFI_STATUS freed = b->FreePool(handles);
  BOOLEAN allowed = freed == EFI_SUCCESS && !target && !unclear && other;
  NOTE("Setup screen check: %s (this GPU=%zu other GPU=%zu unclear=%zu)\n", allowed ? "passed" : "stopped",
       (size_t)target, (size_t)other, (size_t)unclear);
  return allowed;
}

UINT32 GuProbePreMenuCsmStatus(EFI_SYSTEM_TABLE *t) {
  AutoCsmCandidate = NULL;
  CsmProbeComplete = FALSE;
  if (!t || !t->BootServices) return GU_CSM_DISABLED;
  EFI_BOOT_SERVICES *b = t->BootServices;

  BOOLEAN legacy_bios_present = FALSE, legacy_absent = FALSE;
  if (b->LocateProtocol) {
    VOID *legacy_if = NULL;
    EFI_STATUS result = b->LocateProtocol(&LegacyBiosGuid, NULL, &legacy_if);
    legacy_bios_present = result == EFI_SUCCESS && legacy_if != NULL;
    legacy_absent = result == EFI_NOT_FOUND;
  }

  UINT64 attrs = 0;
  BOOLEAN attrs_known = Gu.pci && Gu.pci->Attributes &&
      Gu.pci->Attributes(Gu.pci, EfiPciIoAttributeOperationGet, 0, &attrs) == EFI_SUCCESS;
  if (!attrs_known) attrs = 0;

  BOOLEAN has_nv_agent = FALSE;
  UINT32 driver_ver = 0;
  UINTN driver_size = 0;
  BOOLEAN agents_known = FALSE;
  if (Gu.handle && b->OpenProtocolInformation && b->FreePool) {
    EFI_OPEN_PROTOCOL_INFORMATION_ENTRY *entries = NULL;
    UINTN ec = 0;
    if (b->OpenProtocolInformation(Gu.handle, &PciGuid, &entries, &ec) == EFI_SUCCESS &&
        (entries || ec == 0)) {
      agents_known = TRUE;
      for (UINTN k = 0; k < ec; k++) {
        if ((entries[k].Attributes & EFI_OPEN_PROTOCOL_BY_DRIVER) &&
            entries[k].ControllerHandle == Gu.handle) {
          if (!entries[k].AgentHandle || has_nv_agent) {
            agents_known = FALSE;
            continue;
          }
          has_nv_agent = TRUE;
          EFI_DRIVER_BINDING_PROTOCOL *drv = NULL;
          EFI_LOADED_IMAGE_PROTOCOL *im = NULL;
          if (b->HandleProtocol &&
              b->HandleProtocol(entries[k].AgentHandle, &BindingGuid, (VOID **)&drv) == EFI_SUCCESS &&
              drv) {
            driver_ver = drv->Version;
            if (drv->ImageHandle &&
                b->HandleProtocol(drv->ImageHandle, &ImageGuid, (VOID **)&im) == EFI_SUCCESS &&
                im) {
              driver_size = (UINTN)im->ImageSize;
            }
          }
          if (!driver_size) agents_known = FALSE;
        }
      }
      if (entries && b->FreePool(entries) != EFI_SUCCESS) agents_known = FALSE;
    }
  }

  CsmProbeComplete = (legacy_absent || legacy_bios_present) && attrs_known && agents_known;
  if (!CsmProbeComplete)
    NOTE("Pre-menu CSM probe incomplete: legacy_known=%u attrs_known=%u agents_known=%u\n",
         (unsigned)(legacy_absent || legacy_bios_present), (unsigned)attrs_known, (unsigned)agents_known);
  if (GuDetectCsmVideoDriver(attrs, has_nv_agent, driver_ver, driver_size)) {
    if (CsmProbeComplete && legacy_absent && has_nv_agent &&
        !(attrs & GU_PCI_VGA_ATTRS))
      AutoCsmCandidate = Gu.handle;
    NOTE("Pre-menu CSM probe: LEGACY CSM VIDEO ACTIVE (legacy_bios=%u attrs=%#llx nv_agent=%u ver=%#x size=%zu)\n",
         (unsigned)legacy_bios_present, (unsigned long long)attrs,
         (unsigned)has_nv_agent, (unsigned)driver_ver, (size_t)driver_size);
    return GU_CSM_VIDEO_ACTIVE;
  }
  if (legacy_bios_present) {
    NOTE("Pre-menu CSM probe: BIOS CSM ENABLED (EFI_LEGACY_BIOS_PROTOCOL present; attrs=%#llx ver=%#x size=%zu)\n",
         (unsigned long long)attrs, (unsigned)driver_ver, (size_t)driver_size);
    return GU_CSM_LEGACY_BIOS;
  }
  if (!CsmProbeComplete) return GU_CSM_DISABLED; /* manual menu retains its existing status */
  NOTE("Pre-menu CSM probe: BIOS CSM OFF (pure UEFI; attrs=%#llx ver=%#x size=%zu)\n",
       (unsigned long long)attrs, (unsigned)driver_ver, (size_t)driver_size);
  return GU_CSM_DISABLED;
}

UINT32 GuDetectRebarState(UINT64 bar1_bytes, BOOLEAN has_pcie_cap, BOOLEAN has_rebar_cap,
                          UINT32 rebar_size_code, BOOLEAN is_turing) {
  if (bar1_bytes >= 0x40000000ULL)
    return GU_REBAR_ENABLED;
  if (has_rebar_cap && rebar_size_code >= 9U)
    return GU_REBAR_ENABLED;
  if (has_rebar_cap)
    return GU_REBAR_DISABLED;
  if (bar1_bytes > 0ULL && bar1_bytes <= 0x10000000ULL)
    return (is_turing || has_pcie_cap) ? GU_REBAR_UNSUPPORTED : GU_REBAR_DISABLED;
  if (is_turing)
    return GU_REBAR_UNSUPPORTED;
  return GU_REBAR_UNKNOWN;
}

UINT32 GuProbePreMenuRebarStatus(EFI_SYSTEM_TABLE *t) {
  if (!Gu.pci)
    return GU_REBAR_UNKNOWN;

  BOOLEAN has_pcie_cap = FALSE;
  BOOLEAN has_rebar_cap = FALSE;
  UINT32 rebar_size_code = 0U;
  UINT8 vram_bar_idx = 1U;
  UINT64 bar1_bytes = 0ULL;

  if (Gu.pci->Pci.Read) {
    UINT32 status_cmd = 0U, bar0_lo = 0U;
    if (!EFI_ERROR(Gu.pci->Pci.Read(Gu.pci, EfiPciIoWidthUint32, 0x10U, 1U, &bar0_lo)) &&
        bar0_lo != 0xffffffffU && (bar0_lo & 0x6U) == 0x4U) {
      vram_bar_idx = 2U;
    }

    if (!EFI_ERROR(Gu.pci->Pci.Read(Gu.pci, EfiPciIoWidthUint32, 0x04U, 1U, &status_cmd)) &&
        ((status_cmd >> 16) & 0x0010U) != 0U) {
      UINT32 cap_reg = 0U;
      if (!EFI_ERROR(Gu.pci->Pci.Read(Gu.pci, EfiPciIoWidthUint32, 0x34U, 1U, &cap_reg))) {
        UINT32 cap_ptr = cap_reg & 0xFCU;
        UINTN steps = 0U;
        while (cap_ptr >= 0x40U && cap_ptr <= 0xFCU && (cap_ptr & 3U) == 0U && steps++ < 48U) {
          UINT32 cap_dw = 0U;
          if (EFI_ERROR(Gu.pci->Pci.Read(Gu.pci, EfiPciIoWidthUint32, cap_ptr, 1U, &cap_dw)) ||
              cap_dw == 0xffffffffU) {
            break;
          }
          if ((cap_dw & 0xFFU) == 0x10U) {
            has_pcie_cap = TRUE;
            break;
          }
          UINT32 nxt = (cap_dw >> 8) & 0xFCU;
          if (nxt == 0U || nxt == cap_ptr)
            break;
          cap_ptr = nxt;
        }
      }
    }

    if (has_pcie_cap) {
      UINT32 ext_off = 0x100U;
      UINTN ext_steps = 0U;
      while (ext_off >= 0x100U && ext_off <= 0xFF8U && (ext_off & 3U) == 0U && ext_steps++ < 64U) {
        UINT32 hdr = 0U;
        if (EFI_ERROR(Gu.pci->Pci.Read(Gu.pci, EfiPciIoWidthUint32, ext_off, 1U, &hdr)) ||
            hdr == 0U || hdr == 0xffffffffU) {
          break;
        }
        if ((hdr & 0xFFFFU) == 0x0015U) {
          UINT32 ctrl0 = 0U;
          has_rebar_cap = TRUE;
          if (!EFI_ERROR(Gu.pci->Pci.Read(Gu.pci, EfiPciIoWidthUint32, ext_off + 0x08U, 1U, &ctrl0))) {
            UINT32 nbars = (ctrl0 >> 5) & 0x7U;
            if (nbars == 0U)
              nbars = 1U;
            if (nbars > 6U)
              nbars = 6U;
            for (UINT32 idx = 0U; idx < nbars; idx++) {
              UINT32 ctrl = ctrl0;
              if (idx > 0U &&
                  ((ext_off + 0x08U + idx * 8U > 0xFFCU) ||
                   EFI_ERROR(Gu.pci->Pci.Read(Gu.pci, EfiPciIoWidthUint32, ext_off + 0x08U + idx * 8U, 1U, &ctrl)))) {
                break;
              }
              UINT32 bar_idx = ctrl & 0x7U;
              UINT32 size_code = (ctrl >> 8) & 0x1FU;
              if (bar_idx == vram_bar_idx) {
                rebar_size_code = size_code;
                break;
              }
              if (bar_idx != 0U && bar_idx <= 5U && size_code > rebar_size_code) {
                rebar_size_code = size_code;
              }
            }
          }
          break;
        }
        UINT32 nxt = (hdr >> 20) & 0xFFCU;
        if (nxt == 0U || nxt == ext_off)
          break;
        ext_off = nxt;
      }
    }
  }

  if (Gu.pci->GetBarAttributes) {
    EFI_ACPI_ADDRESS_SPACE_DESCRIPTOR *d = NULL;
    UINT64 support = 0ULL;
    EFI_STATUS bs = Gu.pci->GetBarAttributes(Gu.pci, vram_bar_idx, &support, (VOID **)&d);
    if (bs == EFI_SUCCESS && d && d->Desc == 0x8a && d->ResType == 0 && d->AddrLen > 0ULL) {
      bar1_bytes = d->AddrLen;
    }
    if (d && t && t->BootServices && t->BootServices->FreePool) {
      (VOID)t->BootServices->FreePool(d);
    }
  }

  UINT32 state = GuDetectRebarState(bar1_bytes, has_pcie_cap, has_rebar_cap,
                                    rebar_size_code, Gu.is_turing);
  NOTE("Pre-menu ReBAR probe: state=%u (%s) cap=%u bar1=%llu MB size_code=%u\n",
       (unsigned)state,
       state == GU_REBAR_ENABLED ? "ON" :
       state == GU_REBAR_DISABLED ? "OFF (optional)" :
       state == GU_REBAR_UNSUPPORTED ? "N/A" : "UNKNOWN",
       (unsigned)has_rebar_cap, (unsigned long long)(bar1_bytes >> 20),
       (unsigned)rebar_size_code);
  return state;
}

BOOLEAN GuFindVbiosEfiOptionRom(const UINT8 *rom, UINTN length, GU_VBIOS_EFI_IMAGE *out) {
  if (!rom || length < 0x200 || !out) return FALSE;
  memset(out, 0, sizeof(*out));

  UINTN pos = 0;
  for (UINTN img = 0; img < 16 && pos + 0x1a <= length; img++) {
    UINT16 rom_sig = (UINT16)rom[pos] | ((UINT16)rom[pos + 1] << 8);
    if (rom_sig != 0xaa55 && rom_sig != 0x4e56 && rom_sig != 0xbb77) break;

    UINTN pcir_off = (UINTN)rom[pos + 0x18] | ((UINTN)rom[pos + 0x19] << 8);
    UINTN pcir = pos + pcir_off;
    if (pcir + 0x18 > length) break;

    UINT32 pcir_sig = (UINT32)rom[pcir] | ((UINT32)rom[pcir + 1] << 8) |
                      ((UINT32)rom[pcir + 2] << 16) | ((UINT32)rom[pcir + 3] << 24);
    if (pcir_sig != 0x52494350 && pcir_sig != 0x5344504e && pcir_sig != 0x53494752) break;

    UINTN img_len = ((UINTN)rom[pcir + 0x10] | ((UINTN)rom[pcir + 0x11] << 8)) * 512U;
    UINT8 code_type = rom[pcir + 0x14];
    UINT8 indicator = rom[pcir + 0x15];
    BOOLEAN last = (indicator & 0x80) != 0;

    /* Check for NPDE (NVIDIA PCI Data Extension) */
    UINTN npde_off = (UINTN)rom[pcir + 0x0a] | ((UINTN)rom[pcir + 0x0b] << 8);
    UINTN npde = (pcir + npde_off + 15U) & ~(UINTN)15U;
    if (npde + 10U <= length) {
      UINT32 npde_sig = (UINT32)rom[npde] | ((UINT32)rom[npde + 1] << 8) |
                        ((UINT32)rom[npde + 2] << 16) | ((UINT32)rom[npde + 3] << 24);
      if (npde_sig == 0x4544504e) { /* 'NPDE' */
        UINT16 ext_rev = (UINT16)rom[npde + 4] | ((UINT16)rom[npde + 5] << 8);
        UINT16 ext_len = (UINT16)rom[npde + 6] | ((UINT16)rom[npde + 7] << 8);
        if (ext_rev == 0x100 || ext_rev == 0x101) {
          UINTN sub = ((UINTN)rom[npde + 8] | ((UINTN)rom[npde + 9] << 8)) * 512U;
          if (ext_len > 10 && npde + 11U <= length) {
            last = (rom[npde + 10] & 0x80) != 0;
          } else if (sub < img_len) {
            last = FALSE;
          }
          if (sub != 0) img_len = sub;
        }
      }
    }

    if (!img_len || pos + img_len > length) break;

    /* EFI Expansion ROM: code_type 0x03 or EFI signature 0x0EF1 */
    UINT16 efi_sig = 0;
    if (pos + 8 <= length) {
      efi_sig = (UINT16)rom[pos + 4] | ((UINT16)rom[pos + 5] << 8);
    }
    if (code_type == 0x03 || efi_sig == 0x0ef1) {
      UINTN img_hdr_off = (UINTN)rom[pos + 0x16] | ((UINTN)rom[pos + 0x17] << 8);
      if (img_hdr_off >= 0x1a && img_hdr_off < img_len) {
        out->rom_offset = pos;
        out->rom_bytes = img_len;
        out->payload_offset = pos + img_hdr_off;
        out->payload_bytes = img_len - img_hdr_off;
        out->subsystem = (UINT16)rom[pos + 8] | ((UINT16)rom[pos + 9] << 8);
        out->machine_type = (UINT16)rom[pos + 10] | ((UINT16)rom[pos + 11] << 8);
        out->compressed = ((UINT16)rom[pos + 12] | ((UINT16)rom[pos + 13] << 8)) != 0;
        return TRUE;
      }
    }

    if (last) break;
    pos += img_len;
  }
  return FALSE;
}

typedef struct _EFI_DECOMPRESS_PROTOCOL EFI_DECOMPRESS_PROTOCOL;
typedef EFI_STATUS (EFIAPI *EFI_DECOMPRESS_GET_INFO)(
  IN EFI_DECOMPRESS_PROTOCOL *This,
  IN VOID *Source,
  IN UINT32 SourceSize,
  OUT UINT32 *DestinationSize,
  OUT UINT32 *ScratchSize
  );
typedef EFI_STATUS (EFIAPI *EFI_DECOMPRESS_DECOMPRESS)(
  IN EFI_DECOMPRESS_PROTOCOL *This,
  IN VOID *Source,
  IN UINT32 SourceSize,
  IN OUT VOID *Destination,
  IN UINT32 DestinationSize,
  IN OUT VOID *Scratch,
  IN UINT32 ScratchSize
  );
struct _EFI_DECOMPRESS_PROTOCOL {
  EFI_DECOMPRESS_GET_INFO GetInfo;
  EFI_DECOMPRESS_DECOMPRESS Decompress;
};

#pragma pack(1)
typedef struct {
  MEMMAP_DEVICE_PATH Mem;
  EFI_DEVICE_PATH_PROTOCOL End;
} GU_IN_MEMORY_DEVICE_PATH;

typedef struct {
  VENDOR_DEVICE_PATH Vendor;
  EFI_DEVICE_PATH_PROTOCOL End;
} GU_FALLBACK_GOP_DEVICE_PATH;
#pragma pack()

static BOOLEAN ValidatePeImage(const UINT8 *pe, UINTN size) {
  if (!pe || size < 0x200) return FALSE;
  if (pe[0] != 'M' || pe[1] != 'Z') return FALSE;
  UINT32 lfanew = (UINT32)pe[0x3c] | ((UINT32)pe[0x3d] << 8) |
                  ((UINT32)pe[0x3e] << 16) | ((UINT32)pe[0x3f] << 24);
  if (lfanew > size || size - lfanew < 0x18) return FALSE;
  if (pe[lfanew] != 'P' || pe[lfanew + 1] != 'E' ||
      pe[lfanew + 2] != 0 || pe[lfanew + 3] != 0) return FALSE;
  UINT16 machine = (UINT16)pe[lfanew + 4] | ((UINT16)pe[lfanew + 5] << 8);
  if (machine != 0x8664 && machine != 0x0ebc) return FALSE;
  return TRUE;
}

static EFI_STATUS DecompressVbiosEfiPayload(EFI_SYSTEM_TABLE *t,
                                            const UINT8 *src, UINTN src_len,
                                            UINT8 **dst, UINTN *dst_len) {
  if (!t || !t->BootServices || !src || !src_len || !dst || !dst_len)
    return EFI_INVALID_PARAMETER;
  *dst = NULL;
  *dst_len = 0;

  static EFI_GUID DecompressGuid = { 0xd8117cfeU, 0x94a6U, 0x11d4U, { 0x9a, 0x3a, 0x00, 0x90, 0x27, 0x3f, 0xc1, 0x4d } };
  EFI_DECOMPRESS_PROTOCOL *decomp = NULL;
  EFI_STATUS s = t->BootServices->LocateProtocol(&DecompressGuid, NULL, (VOID **)&decomp);
  if (s != EFI_SUCCESS || !decomp || !decomp->GetInfo || !decomp->Decompress) {
    GuLog("Decompress: EFI_DECOMPRESS_PROTOCOL not available (%#llx)\n", (unsigned long long)s);
    return s != EFI_SUCCESS ? s : EFI_UNSUPPORTED;
  }

  UINT32 out_size = 0, scratch_size = 0;
  s = decomp->GetInfo(decomp, (VOID *)src, (UINT32)src_len, &out_size, &scratch_size);
  if (s != EFI_SUCCESS || !out_size || out_size > 2U * 1024U * 1024U || scratch_size > 2U * 1024U * 1024U) {
    GuLog("Decompress GetInfo failed: status=%#llx out=%u scratch=%u\n",
          (unsigned long long)s, out_size, scratch_size);
    return s != EFI_SUCCESS ? s : EFI_BAD_BUFFER_SIZE;
  }

  VOID *out_buf = NULL, *scratch_buf = NULL;
  s = t->BootServices->AllocatePool(EfiBootServicesData, out_size, &out_buf);
  if (s != EFI_SUCCESS || !out_buf) return EFI_OUT_OF_RESOURCES;

  if (scratch_size) {
    s = t->BootServices->AllocatePool(EfiBootServicesData, scratch_size, &scratch_buf);
    if (s != EFI_SUCCESS || !scratch_buf) {
      (VOID)t->BootServices->FreePool(out_buf);
      return EFI_OUT_OF_RESOURCES;
    }
  }

  s = decomp->Decompress(decomp, (VOID *)src, (UINT32)src_len,
                         out_buf, out_size, scratch_buf, scratch_size);
  if (scratch_buf) (VOID)t->BootServices->FreePool(scratch_buf);

  if (s != EFI_SUCCESS) {
    GuLog("Decompress failed: %#llx\n", (unsigned long long)s);
    (VOID)t->BootServices->FreePool(out_buf);
    return s;
  }

  *dst = (UINT8 *)out_buf;
  *dst_len = (UINTN)out_size;
  return EFI_SUCCESS;
}

static VOID ConnectChildGopHandles(EFI_SYSTEM_TABLE *t, EFI_HANDLE pci_handle) {
  if (!t || !t->BootServices || !t->BootServices->LocateHandleBuffer) return;
  EFI_HANDLE *handles = NULL;
  UINTN count = 0;
  if (t->BootServices->LocateHandleBuffer(ByProtocol, &GopGuid, NULL, &count, &handles) != EFI_SUCCESS || !handles)
    return;
  for (UINTN i = 0; i < count; i++) {
    EFI_HANDLE h = handles[i];
    if (h == pci_handle) continue;
    VOID *dummy = NULL;
    if (Interface(h, &PciGuid, &dummy) == EFI_SUCCESS) continue;
    if (!GopOnTarget(h)) continue;
    if (t->BootServices->ConnectController) {
      EFI_STATUS cs = t->BootServices->ConnectController(h, NULL, NULL, TRUE);
      GuLog("Layer 1 child GOP connect: handle=%#llx status=%#llx\n",
            (unsigned long long)(UINTN)h, (unsigned long long)cs);
    }
  }
  if (t->BootServices->FreePool) (VOID)t->BootServices->FreePool(handles);
}

static BOOLEAN TryBindStagedVbiosEfiGop(EFI_SYSTEM_TABLE *t, EFI_HANDLE image, EFI_HANDLE pci_handle) {
  const UINT8 *payload = NULL;
  UINTN payload_bytes = 0;
  UINT16 machine_type = 0;
  BOOLEAN compressed = FALSE;
  if (!GuGetStagedVbiosEfiImage(&payload, &payload_bytes, &machine_type, &compressed) ||
      !payload || !payload_bytes) {
    GuLog("Layer 1 VBIOS GOP: no staged image available\n");
    return FALSE;
  }

  UINT8 *pe_buf = NULL;
  UINTN pe_size = 0;
  BOOLEAN decompressed_alloc = FALSE;

  if (compressed) {
    EFI_STATUS ds = DecompressVbiosEfiPayload(t, payload, payload_bytes, &pe_buf, &pe_size);
    if (ds != EFI_SUCCESS || !pe_buf || !pe_size) {
      GuLog("Layer 1 VBIOS GOP decompression failed: %#llx\n", (unsigned long long)ds);
      return FALSE;
    }
    decompressed_alloc = TRUE;
  } else {
    pe_buf = (UINT8 *)payload;
    pe_size = payload_bytes;
  }

  if (!ValidatePeImage(pe_buf, pe_size)) {
    GuLog("Layer 1 VBIOS GOP PE validation failed (size=%zu)\n", pe_size);
    if (decompressed_alloc && t->BootServices && t->BootServices->FreePool) {
      (VOID)t->BootServices->FreePool(pe_buf);
    }
    return FALSE;
  }

  GU_IN_MEMORY_DEVICE_PATH dp;
  memset(&dp, 0, sizeof(dp));
  dp.Mem.Header.Type = HARDWARE_DEVICE_PATH;
  dp.Mem.Header.SubType = HW_MEMMAP_DP;
  dp.Mem.Header.Length[0] = (UINT8)(sizeof(MEMMAP_DEVICE_PATH) & 0xFF);
  dp.Mem.Header.Length[1] = (UINT8)((sizeof(MEMMAP_DEVICE_PATH) >> 8) & 0xFF);
  dp.Mem.MemoryType = EfiBootServicesCode;
  dp.Mem.StartingAddress = (EFI_PHYSICAL_ADDRESS)(UINTN)pe_buf;
  dp.Mem.EndingAddress = (EFI_PHYSICAL_ADDRESS)((UINTN)pe_buf + (pe_size ? (pe_size - 1U) : 0U));
  dp.End.Type = END_DEVICE_PATH_TYPE;
  dp.End.SubType = END_ENTIRE_DEVICE_PATH_SUBTYPE;
  dp.End.Length[0] = 4;
  dp.End.Length[1] = 0;

  EFI_HANDLE drv_image = NULL;
  EFI_STATUS s = t->BootServices->LoadImage(
      FALSE, image, (EFI_DEVICE_PATH_PROTOCOL *)&dp,
      (VOID *)pe_buf, pe_size, &drv_image);
  if (s != EFI_SUCCESS || !drv_image) {
    GuLog("Layer 1 VBIOS GOP LoadImage failed: %#llx\n", (unsigned long long)s);
    if (decompressed_alloc && t->BootServices && t->BootServices->FreePool) {
      (VOID)t->BootServices->FreePool(pe_buf);
    }
    return FALSE;
  }

  s = t->BootServices->StartImage(drv_image, NULL, NULL);
  GuLog("Layer 1 VBIOS GOP StartImage: %#llx\n", (unsigned long long)s);

  if (decompressed_alloc && t->BootServices && t->BootServices->FreePool) {
    (VOID)t->BootServices->FreePool(pe_buf);
    decompressed_alloc = FALSE;
  }

  if (s != EFI_SUCCESS) {
    return FALSE;
  }

  EFI_DRIVER_BINDING_PROTOCOL *binding = NULL;
  (VOID)Interface(drv_image, &BindingGuid, (VOID **)&binding);

  if (!binding && t->BootServices->LocateHandleBuffer) {
    EFI_HANDLE *bhandles = NULL;
    UINTN bcount = 0;
    if (t->BootServices->LocateHandleBuffer(ByProtocol, &BindingGuid, NULL, &bcount, &bhandles) == EFI_SUCCESS && bhandles) {
      for (UINTN bi = 0; bi < bcount; bi++) {
        EFI_DRIVER_BINDING_PROTOCOL *candidate = NULL;
        if (Interface(bhandles[bi], &BindingGuid, (VOID **)&candidate) == EFI_SUCCESS && candidate) {
          if (candidate->ImageHandle == drv_image) {
            binding = candidate;
            break;
          }
        }
      }
      if (t->BootServices->FreePool) (VOID)t->BootServices->FreePool(bhandles);
    }
  }

  if (binding && binding->Supported && binding->Start) {
    s = binding->Supported(binding, pci_handle, NULL);
    GuLog("Layer 1 DriverBinding Supported: %#llx\n", (unsigned long long)s);
    if (s == EFI_SUCCESS) {
      s = binding->Start(binding, pci_handle, NULL);
      GuLog("Layer 1 DriverBinding Start: %#llx\n", (unsigned long long)s);
      if (s == EFI_SUCCESS) {
        ConnectChildGopHandles(t, pci_handle);
        return TRUE;
      }
    }
  }

  return FALSE;
}

static UINTN CountLinearGops(VOID) {
  EFI_BOOT_SERVICES *b = Plan.table ? Plan.table->BootServices : NULL;
  if (!b || !b->LocateHandleBuffer) return 0;
  EFI_HANDLE *handles = NULL;
  UINTN count = 0, linear = 0;
  if (b->LocateHandleBuffer(ByProtocol, &GopGuid, NULL, &count, &handles) != EFI_SUCCESS || !handles)
    return 0;
  for (UINTN i = 0; i < count; i++) {
    EFI_GRAPHICS_OUTPUT_PROTOCOL *gop = NULL;
    if (Interface(handles[i], &GopGuid, (VOID **)&gop) == EFI_SUCCESS && gop && gop->Mode && gop->Mode->Info) {
      if (gop->Mode->FrameBufferBase != 0 && gop->Mode->FrameBufferSize != 0 &&
          gop->Mode->Info->PixelFormat != PixelBltOnly) {
        linear++;
      }
    }
  }
  if (b->FreePool) (VOID)b->FreePool(handles);
  return linear;
}

static EFI_GRAPHICS_OUTPUT_MODE_INFORMATION FallbackInfo = {
  0,
  1024,
  768,
  PixelBlueGreenRedReserved8BitPerColor,
  { 0, 0, 0, 0 },
  1024
};

static EFI_GRAPHICS_OUTPUT_PROTOCOL_MODE FallbackMode = {
  1,
  0,
  &FallbackInfo,
  sizeof(FallbackInfo),
  0,
  0
};

static EFI_STATUS EFIAPI FallbackGopQueryMode(
    EFI_GRAPHICS_OUTPUT_PROTOCOL *This,
    UINT32 ModeNumber,
    UINTN *SizeOfInfo,
    EFI_GRAPHICS_OUTPUT_MODE_INFORMATION **Info) {
  if (!This || !SizeOfInfo || !Info || ModeNumber != 0) return EFI_INVALID_PARAMETER;
  if (!Plan.table || !Plan.table->BootServices || !Plan.table->BootServices->AllocatePool) return EFI_UNSUPPORTED;
  VOID *copy = NULL;
  EFI_STATUS s = Plan.table->BootServices->AllocatePool(EfiBootServicesData, sizeof(FallbackInfo), &copy);
  if (s != EFI_SUCCESS || !copy) return EFI_OUT_OF_RESOURCES;
  memcpy(copy, &FallbackInfo, sizeof(FallbackInfo));
  *SizeOfInfo = sizeof(FallbackInfo);
  *Info = (EFI_GRAPHICS_OUTPUT_MODE_INFORMATION *)copy;
  return EFI_SUCCESS;
}

static EFI_STATUS EFIAPI FallbackGopSetMode(
    EFI_GRAPHICS_OUTPUT_PROTOCOL *This,
    UINT32 ModeNumber) {
  if (!This || ModeNumber != 0) return EFI_UNSUPPORTED;
  if (FallbackMode.FrameBufferBase && FallbackMode.FrameBufferSize) {
    memset((VOID *)(UINTN)FallbackMode.FrameBufferBase, 0, FallbackMode.FrameBufferSize);
  }
  return EFI_SUCCESS;
}

static EFI_STATUS EFIAPI FallbackGopBlt(
    EFI_GRAPHICS_OUTPUT_PROTOCOL *This,
    EFI_GRAPHICS_OUTPUT_BLT_PIXEL *BltBuffer,
    EFI_GRAPHICS_OUTPUT_BLT_OPERATION BltOperation,
    UINTN SourceX, UINTN SourceY,
    UINTN DestinationX, UINTN DestinationY,
    UINTN Width, UINTN Height, UINTN Delta) {
  if (!This || !FallbackMode.FrameBufferBase) return EFI_DEVICE_ERROR;
  if (Width == 0 || Height == 0) return EFI_INVALID_PARAMETER;
  UINTN fb_w = FallbackInfo.HorizontalResolution;
  UINTN fb_h = FallbackInfo.VerticalResolution;
  UINT32 *fb = (UINT32 *)(UINTN)FallbackMode.FrameBufferBase;

  if (BltOperation == EfiBltVideoFill) {
    if (!BltBuffer) return EFI_INVALID_PARAMETER;
    if (DestinationX > fb_w || Width > fb_w - DestinationX ||
        DestinationY > fb_h || Height > fb_h - DestinationY) return EFI_INVALID_PARAMETER;
    UINT32 pixel = *(UINT32 *)BltBuffer;
    for (UINTN y = 0; y < Height; y++) {
      UINT32 *dst_line = fb + (DestinationY + y) * fb_w + DestinationX;
      for (UINTN x = 0; x < Width; x++) dst_line[x] = pixel;
    }
    return EFI_SUCCESS;
  }
  if (BltOperation == EfiBltBufferToVideo) {
    if (!BltBuffer || (Delta % sizeof(UINT32)) != 0) return EFI_INVALID_PARAMETER;
    if (DestinationX > fb_w || Width > fb_w - DestinationX ||
        DestinationY > fb_h || Height > fb_h - DestinationY) return EFI_INVALID_PARAMETER;
    UINTN src_stride = Delta ? Delta / sizeof(UINT32) : Width;
    if (SourceX > src_stride || Width > src_stride - SourceX) return EFI_INVALID_PARAMETER;
    for (UINTN y = 0; y < Height; y++) {
      UINT32 *dst_line = fb + (DestinationY + y) * fb_w + DestinationX;
      const UINT32 *src_line = (const UINT32 *)BltBuffer + (SourceY + y) * src_stride + SourceX;
      for (UINTN x = 0; x < Width; x++) dst_line[x] = src_line[x];
    }
    return EFI_SUCCESS;
  }
  if (BltOperation == EfiBltVideoToBltBuffer) {
    if (!BltBuffer || (Delta % sizeof(UINT32)) != 0) return EFI_INVALID_PARAMETER;
    if (SourceX > fb_w || Width > fb_w - SourceX ||
        SourceY > fb_h || Height > fb_h - SourceY) return EFI_INVALID_PARAMETER;
    UINTN dst_stride = Delta ? Delta / sizeof(UINT32) : Width;
    if (DestinationX > dst_stride || Width > dst_stride - DestinationX) return EFI_INVALID_PARAMETER;
    for (UINTN y = 0; y < Height; y++) {
      const UINT32 *src_line = fb + (SourceY + y) * fb_w + SourceX;
      UINT32 *dst_line = (UINT32 *)BltBuffer + (DestinationY + y) * dst_stride + DestinationX;
      for (UINTN x = 0; x < Width; x++) dst_line[x] = src_line[x];
    }
    return EFI_SUCCESS;
  }
  if (BltOperation == EfiBltVideoToVideo) {
    if (SourceX > fb_w || Width > fb_w - SourceX ||
        SourceY > fb_h || Height > fb_h - SourceY ||
        DestinationX > fb_w || Width > fb_w - DestinationX ||
        DestinationY > fb_h || Height > fb_h - DestinationY) return EFI_INVALID_PARAMETER;
    for (UINTN y_idx = 0; y_idx < Height; y_idx++) {
      UINTN y = (DestinationY <= SourceY) ? y_idx : (Height - 1 - y_idx);
      UINT32 *dst_line = fb + (DestinationY + y) * fb_w + DestinationX;
      const UINT32 *src_line = fb + (SourceY + y) * fb_w + SourceX;
      if (dst_line == src_line) continue;
      if (DestinationX <= SourceX) {
        for (UINTN x = 0; x < Width; x++) dst_line[x] = src_line[x];
      } else {
        for (UINTN x = Width; x > 0; x--) dst_line[x - 1] = src_line[x - 1];
      }
    }
    return EFI_SUCCESS;
  }
  return EFI_INVALID_PARAMETER;
}

static EFI_GRAPHICS_OUTPUT_PROTOCOL FallbackGop = {
  FallbackGopQueryMode,
  FallbackGopSetMode,
  FallbackGopBlt,
  &FallbackMode
};

static EFI_HANDLE FallbackHandle = NULL;

static EFI_STATUS InstallFallbackGop(EFI_SYSTEM_TABLE *t) {
  if (FallbackHandle) return EFI_SUCCESS;
  if (!t || !t->BootServices || !t->BootServices->AllocatePages ||
      !t->BootServices->InstallMultipleProtocolInterfaces) {
    return EFI_UNSUPPORTED;
  }

  UINTN pages = (1024U * 768U * 4U + 4095U) / 4096U;
  EFI_PHYSICAL_ADDRESS fb_addr = 0xFFFFFFFFULL;
  EFI_STATUS s = t->BootServices->AllocatePages(AllocateMaxAddress, EfiReservedMemoryType, pages, &fb_addr);
  if (s != EFI_SUCCESS) {
    s = t->BootServices->AllocatePages(AllocateAnyPages, EfiReservedMemoryType, pages, &fb_addr);
  }
  if (s != EFI_SUCCESS || fb_addr == 0) {
    GuLog("Fallback GOP: AllocatePages failed (%#llx)\n", (unsigned long long)s);
    return s != EFI_SUCCESS ? s : EFI_OUT_OF_RESOURCES;
  }

  memset((VOID *)(UINTN)fb_addr, 0, pages * 4096U);
  FallbackMode.FrameBufferBase = fb_addr;
  FallbackMode.FrameBufferSize = 1024U * 768U * 4U;
  FallbackMode.Info = &FallbackInfo;
  FallbackMode.SizeOfInfo = sizeof(FallbackInfo);
  FallbackMode.MaxMode = 1;
  FallbackMode.Mode = 0;

  static EFI_GUID FallbackGuid = { 0x9f5c4b1a, 0x738d, 0x4e6b, { 0x8a, 0x12, 0xd0, 0x3f, 0x7a, 0x5b, 0x9c, 0x11 } };
  static GU_FALLBACK_GOP_DEVICE_PATH FallbackDp;
  FallbackDp.Vendor.Header.Type = HARDWARE_DEVICE_PATH;
  FallbackDp.Vendor.Header.SubType = HW_VENDOR_DP;
  FallbackDp.Vendor.Header.Length[0] = (UINT8)(sizeof(VENDOR_DEVICE_PATH) & 0xFF);
  FallbackDp.Vendor.Header.Length[1] = (UINT8)((sizeof(VENDOR_DEVICE_PATH) >> 8) & 0xFF);
  FallbackDp.Vendor.Guid = FallbackGuid;
  FallbackDp.End.Type = END_DEVICE_PATH_TYPE;
  FallbackDp.End.SubType = END_ENTIRE_DEVICE_PATH_SUBTYPE;
  FallbackDp.End.Length[0] = 4;
  FallbackDp.End.Length[1] = 0;

  s = t->BootServices->InstallMultipleProtocolInterfaces(
      &FallbackHandle,
      &GopGuid, &FallbackGop,
      &PathGuid, &FallbackDp,
      NULL);
  if (s == EFI_SUCCESS && FallbackHandle && t->BootServices->ConnectController) {
    (VOID)t->BootServices->ConnectController(FallbackHandle, NULL, NULL, TRUE);
  }
  return s;
}

EFI_STATUS GuReconnectDisplayAfterUnlock(EFI_SYSTEM_TABLE *t, EFI_HANDLE image,
                                         EFI_HANDLE pci_handle, BOOLEAN allow_fallback_gop) {
  if (!GuUnlockIsCsmVideo(pci_handle)) {
    if (t && t->BootServices && t->BootServices->ConnectController && pci_handle) {
      (VOID)t->BootServices->ConnectController(pci_handle, NULL, NULL, TRUE);
    }
    if (t && t->BootServices && t->BootServices->ConnectController && t->ConsoleOutHandle) {
      (VOID)t->BootServices->ConnectController(t->ConsoleOutHandle, NULL, NULL, TRUE);
    }
    if (t && t->BootServices && t->BootServices->Stall) {
      t->BootServices->Stall(200000);
    }
    if (t && t->ConOut && t->ConOut->Reset) {
      (VOID)t->ConOut->Reset(t->ConOut, FALSE);
    }
    if (allow_fallback_gop) {
      GuReleaseStagedVbiosEfiImage();
    }
    return EFI_SUCCESS;
  }

  GuLog("CSM display reconnect: bypassing legacy CsmVideo connect on PCI handle %#llx\n",
        (unsigned long long)(UINTN)pci_handle);

  BOOLEAN layer1_ok = TryBindStagedVbiosEfiGop(t, image, pci_handle);
  GuLog("CSM display reconnect: Layer 1 VBIOS Option ROM GOP bind result=%u\n", (unsigned)layer1_ok);

  UINTN linear_gops = CountLinearGops();
  GuLog("CSM display reconnect: linear GOP count=%zu\n", (size_t)linear_gops);

  if (linear_gops == 0 && allow_fallback_gop) {
    EFI_STATUS fb_status = InstallFallbackGop(t);
    GuLog("CSM display reconnect: Layer 2 fallback GOP installation result=%#llx\n",
          (unsigned long long)fb_status);
  }

  if (t && t->BootServices && t->BootServices->ConnectController && t->ConsoleOutHandle) {
    (VOID)t->BootServices->ConnectController(t->ConsoleOutHandle, NULL, NULL, TRUE);
  }
  if (t && t->BootServices && t->BootServices->Stall) {
    t->BootServices->Stall(200000);
  }
  if (t && t->ConOut && t->ConOut->Reset) {
    (VOID)t->ConOut->Reset(t->ConOut, FALSE);
  }
  if (allow_fallback_gop) {
    GuReleaseStagedVbiosEfiImage();
  }
  return EFI_SUCCESS;
}

