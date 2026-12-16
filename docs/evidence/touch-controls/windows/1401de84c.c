undefined8 FUN_1401de84c(undefined8 param_1)
{
  char cVar1;
  undefined8 uVar2;
  undefined4 *puVar3;
  void *pvVar4;
  undefined8 uVar5;
  longlong lVar6;
  int *piVar7;
  char cVar8;
  undefined8 uVar9;
  float fVar10;
  undefined1 auStack_118 [32];
  void *local_f8;
  void *local_f0;
  undefined1 local_e8 [16];
  undefined8 local_d8;
  undefined8 local_d0;
  undefined8 local_c8;
  undefined1 local_c0 [32];
  undefined1 local_a0;
  undefined7 uStack_9f;
  undefined8 local_90;
  ulonglong local_88;
  undefined1 local_80 [56];
  ulonglong local_48;
  local_c8 = 0xfffffffffffffffe;
  local_48 = DAT_1403fff60 ^ (ulonglong)auStack_118;
  uVar9 = 0;
  local_f8 = (void *)((ulonglong)local_f8 & 0xffffffff00000000);
  FUN_1401ded28(1);
  if (DAT_14040b5f9 != '\0') {
    DAT_14040b474 = DAT_14040b474 - ((int)DAT_14040b470 + (int)DAT_14040b478);
    DAT_14040b5f9 = '\0';
    local_88 = 0xf;
    local_90 = 0;
    local_a0 = 0;
    FUN_140004e60(&local_a0,"Forcing GUI reset",0x11);
    FUN_14020a198(&local_a0);
    if (DAT_14040b478 < 169.907) {
      DAT_14040b474 = DAT_14040b474 - DAT_14040b470;
    }
    local_88 = 0xf;
    local_90 = 0;
    local_a0 = 0;
    FUN_140004e60(&local_a0,"defaultScrollProgress",0x15);
    uVar2 = FUN_1400a6e18();
    puVar3 = (undefined4 *)FUN_1400a4594(uVar2,&local_a0);
    *puVar3 = 1;
    puVar3[4] = 0;
    if (*(longlong *)(puVar3 + 0x10) != 0) {
      FUN_14000b018(*(longlong *)(puVar3 + 0x10),puVar3);
    }
    if (0xf < local_88) {
      FUN_140004184(CONCAT71(uStack_9f,local_a0),local_88 + 1,1);
    }
    local_88 = 0xf;
    local_90 = 0;
    local_a0 = 0;
    FUN_140004e60(&local_a0,"defaultInventoryHeight",0x16);
    fVar10 = (float)FUN_14008fc78();
    uVar2 = FUN_1400a6e18();
    puVar3 = (undefined4 *)FUN_1400a4594(uVar2,&local_a0);
    *puVar3 = 1;
    puVar3[4] = fVar10 * 0.7;
    if (*(longlong *)(puVar3 + 0x10) != 0) {
      FUN_14000b018(*(longlong *)(puVar3 + 0x10),puVar3);
    }
    if (0xf < local_88) {
      FUN_140004184(CONCAT71(uStack_9f,local_a0),local_88 + 1,1);
    }
    local_88 = 0xf;
    local_90 = 0;
    local_a0 = 0;
    FUN_140004e60(&local_a0,"defaultLogHeight",0x10);
    fVar10 = (float)FUN_14008fc78();
    uVar2 = FUN_1400a6e18();
    puVar3 = (undefined4 *)FUN_1400a4594(uVar2,&local_a0);
    *puVar3 = 1;
    puVar3[4] = fVar10 * 0.7;
    if (*(longlong *)(puVar3 + 0x10) != 0) {
      FUN_14000b018(*(longlong *)(puVar3 + 0x10),puVar3);
    }
    if (0xf < local_88) {
      FUN_140004184(CONCAT71(uStack_9f,local_a0),local_88 + 1,1);
    }
    fVar10 = (float)FUN_14008fc78();
    DAT_14040b564 = fVar10 * 0.7;
    fVar10 = (float)FUN_14008fc78();
    DAT_14040b598 = fVar10 * 0.7;
  }
  uVar2 = FUN_1400a6e70();
  FUN_1401a8a18(uVar2);
  pvVar4 = operator_new(0x160);
  uVar2 = uVar9;
  local_f8 = pvVar4;
  if (pvVar4 != (void *)0x0) {
    local_d0 = 0xf;
    local_d8 = 0;
    local_e8[0] = 0;
    FUN_140004e60(local_e8,"GameMenu",8);
    uVar2 = FUN_14001d394(pvVar4,local_e8);
  }
  uVar5 = FUN_14001daa8(param_1,uVar2);
  FUN_1401df008();
  FUN_1400999a8("Game menu created");
  local_f0 = operator_new(0xf0);
  uVar2 = uVar9;
  if (local_f0 != (void *)0x0) {
    uVar2 = FUN_14001a0c8(local_f0);
  }
  lVar6 = FUN_14001e3b0(uVar5,uVar2);
  FUN_140031240(local_80,FUN_1401e0974);
  local_88 = 0xf;
  local_90 = 0;
  local_a0 = 0;
  FUN_140004e60(&local_a0,"OnActivated",0xb);
  uVar2 = FUN_14006a564(lVar6 + 0x48,&local_a0);
  FUN_14003175c(uVar2,local_c0,local_80,0);
  FUN_140082dac(local_c0);
  if (0xf < local_88) {
    FUN_140004184(CONCAT71(uStack_9f,local_a0),local_88 + 1,1);
  }
  local_88 = 0xf;
  local_90 = 0;
  local_a0 = 0;
  FUN_140012d98(local_80);
  local_88 = 0xf;
  local_90 = 0;
  local_a0 = 0;
  FUN_140004e60(&local_a0,"keycode",7);
  puVar3 = (undefined4 *)FUN_14006a64c(lVar6 + 0x48,&local_a0);
  *puVar3 = 5;
  puVar3[4] = 500000;
  if (*(longlong *)(puVar3 + 0x10) != 0) {
    FUN_14000b018(*(longlong *)(puVar3 + 0x10),puVar3);
  }
  if (0xf < local_88) {
    FUN_140004184(CONCAT71(uStack_9f,local_a0),local_88 + 1,1);
  }
  FUN_1401fd87c(uVar5);
  DAT_14040b474 = DAT_14040b474 - ((int)DAT_14040b470 + (int)DAT_14040b478);
  cVar1 = FUN_1400a15f4();
  if (cVar1 != '\0') {
    local_88 = 0xf;
    local_90 = 0;
    local_a0 = 0;
    FUN_140004e60(&local_a0,"touch",5);
    uVar9 = 1;
    local_f8 = (void *)CONCAT44(local_f8._4_4_,1);
    uVar2 = FUN_1400a6e18();
    piVar7 = (int *)FUN_1400a4594(uVar2,&local_a0);
    if (*piVar7 == 0) {
      *piVar7 = 5;
      piVar7[4] = 0;
      if (*(longlong *)(piVar7 + 0x10) != 0) {
        FUN_14000b018(*(longlong *)(piVar7 + 0x10),piVar7);
      }
    }
    cVar1 = '\x01';
    cVar8 = '\0';
    if (piVar7[4] == 0) goto LAB_1401decbf;
  }
  cVar1 = (char)uVar9;
  cVar8 = '\x01';
LAB_1401decbf:
  if ((cVar1 != '\0') && (0xf < local_88)) {
    FUN_140004184(CONCAT71(uStack_9f,local_a0),local_88 + 1,1);
  }
  if (cVar8 != '\0') {
    FUN_1401fb5c8(uVar5);
  }
  FUN_1401e0f60(uVar5);
  return uVar5;
}