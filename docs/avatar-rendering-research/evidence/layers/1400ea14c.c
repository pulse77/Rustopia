
void FUN_1400ea14c(longlong param_1,undefined4 param_2,undefined4 param_3,uint param_4,uint param_5,
                  uint param_6,undefined1 param_7)

{
  byte bVar1;
  undefined1 uVar2;
  int iVar3;
  longlong *plVar4;
  bool bVar5;
  char cVar6;
  undefined4 uVar7;
  int iVar8;
  undefined8 uVar9;
  longlong lVar10;
  longlong lVar11;
  longlong lVar12;
  short *psVar13;
  longlong *plVar14;
  ulonglong uVar15;
  uint uVar16;
  float fVar17;
  uint local_res20;
  ulonglong local_a8;
  undefined4 local_a0;
  undefined4 local_9c;
  undefined4 local_90;
  undefined4 local_8c;
  undefined4 local_80;
  undefined4 local_7c;
  
  if (DAT_14040a8b0 < 159.82) {
    DAT_14040a8ac = DAT_14040a8ac - DAT_14040a8a8;
  }
  local_res20 = param_4;
  if ((*(byte *)(*(longlong *)(param_1 + 8) + 0x1226) & 1) != 0) {
    local_res20 = 0x2b6;
    DAT_14040a8ac = DAT_14040a8ac - ((int)DAT_14040a8a8 + (int)DAT_14040a8b0);
  }
  lVar10 = *(longlong *)(param_1 + 8);
  if ((*(char *)(lVar10 + 0x125e) == '\0') && (local_res20 != 0)) {
    bVar5 = false;
    if ((*(byte *)(lVar10 + 0x1226) & 1) == 0) {
      plVar14 = *(longlong **)(lVar10 + 0x1600);
      local_a8 = 0;
      uVar15 = (ulonglong)((longlong)*(longlong **)(lVar10 + 0x1608) + (7 - (longlong)plVar14)) >> 3
      ;
      if (*(longlong **)(lVar10 + 0x1608) < plVar14) {
        uVar15 = 0;
      }
      if (uVar15 != 0) {
        do {
          plVar4 = (longlong *)*plVar14;
          if (*(uint *)((longlong)plVar4 + 0x1c) == local_res20) {
            (**(code **)(*plVar4 + 0xa0))
                      (plVar4,param_2,param_3,local_res20,param_5,param_6,param_7);
            DAT_14040a8b0 = DAT_14040a8b0 + 7.0;
            cVar6 = (**(code **)(*plVar4 + 0x138))(plVar4);
            if (cVar6 != '\0') {
              bVar5 = true;
            }
          }
          local_a8 = local_a8 + 1;
          plVar14 = plVar14 + 1;
        } while (local_a8 != uVar15);
        if (bVar5) {
          return;
        }
      }
    }
    uVar9 = FUN_1400a6ea0();
    lVar10 = FUN_1402a5bcc(uVar9,local_res20 & 0xffff,0);
    lVar11 = FUN_1400a20d8();
    uVar16 = 0;
    lVar11 = (longlong)(int)local_res20 * 0x378 + *(longlong *)(lVar11 + 8);
    if ((*(int *)(lVar11 + 0x58) == 4) || (*(int *)(lVar11 + 0x58) == 7)) {
      lVar12 = FUN_1400a2050();
      uVar16 = *(uint *)(lVar12 + 0x2ec) / 200 & 1;
    }
    lVar12 = FUN_1400ad08c(*(undefined8 *)(param_1 + 8));
    if ((*(short *)(lVar12 + 2) == 0x1cda) &&
       (psVar13 = (short *)FUN_1400ad08c(*(undefined8 *)(param_1 + 8)), *psVar13 == 0x1cdc)) {
      lVar12 = FUN_1400a2050();
      uVar16 = (*(uint *)(lVar12 + 0x2ec) / 200) % 6;
    }
    if (*(int *)(lVar11 + 0x58) != 0xe) {
      param_5 = param_6;
    }
    if ((*(int *)(lVar11 + 0x58) == 0x19) && (0xe0 < (param_5 & 0xff))) {
      uVar7 = FUN_1400d9bdc((int)(float)*(int *)(lVar11 + 0x10c));
      param_5 = FUN_1400905d4(uVar7,param_5,0x3f800000);
    }
    if ((*(int *)(*(longlong *)(param_1 + 8) + 0x15e4) != 0) && (0xe0 < (param_5 & 0xff))) {
      param_5 = *(uint *)(*(longlong *)(param_1 + 8) + 0x15ec);
    }
    local_a8 = lVar10;
    if (((*(uint *)(lVar11 + 0x58) < 0x28) &&
        ((0xc008500000U >> ((longlong)*(int *)(lVar11 + 0x58) & 0x3fU) & 1) != 0)) &&
       (0xe0 < (param_5 & 0xff))) {
      lVar12 = FUN_1400a20d8();
      local_a8 = (longlong)(int)(local_res20 + 1) * 0x378 + *(longlong *)(lVar12 + 8);
      param_5 = FUN_1400905d4(*(undefined4 *)(local_a8 + 0xc4),param_6,0x3f800000);
    }
    local_90 = *(undefined4 *)(param_1 + 0x48);
    local_8c = *(undefined4 *)(param_1 + 0x4c);
    bVar1 = *(byte *)(lVar11 + 0x60);
    local_a0 = 0;
    local_9c = 0;
    uVar2 = *(undefined1 *)(lVar11 + 0x61);
    local_80 = param_2;
    local_7c = param_3;
    uVar9 = FUN_1401b4b80();
    FUN_1402a70d8(uVar9,lVar10,bVar1 + uVar16,uVar2,&local_80,&local_90,2,param_5,0,&local_a0,
                  param_7,0);
    if ((*(int *)(lVar11 + 0x58) == 0x13) || (*(int *)(lVar11 + 0x58) == 0x2d)) {
      iVar3 = *(int *)(lVar11 + 0x10c);
      uVar9 = FUN_1400a2050();
      uVar7 = FUN_1400077e8(uVar9);
      iVar8 = FUN_140008a88(uVar7);
      fVar17 = (float)FUN_140091658(iVar3,iVar3 / 10 + iVar8 + (iVar3 / 0xd) * 10);
      local_80 = 0;
      DAT_14040a8ac = DAT_14040a8ac + 1;
      local_90 = *(undefined4 *)(param_1 + 0x48);
      local_8c = *(undefined4 *)(param_1 + 0x4c);
      bVar1 = *(byte *)(lVar11 + 0x60);
      local_7c = 0;
      uVar2 = *(undefined1 *)(lVar11 + 0x61);
      local_a0 = param_2;
      local_9c = param_3;
      uVar9 = FUN_1401b4b80();
      FUN_1402a70d8(uVar9,lVar10,bVar1 + uVar16 + 1,uVar2,&local_a0,&local_90,2,
                    ((((int)param_5 >> 0x18) * 0x100 + ((int)param_5 >> 0x10 & 0xffU)) * 0x100 +
                    ((int)param_5 >> 8 & 0xffU)) * 0x100 - (int)((fVar17 + 1.0) * 0.5 * -255.0),0,
                    &local_80,param_7,0);
    }
    if (((*(uint *)(lVar11 + 0x58) < 0x28) &&
        ((0xc008500000U >> ((longlong)*(int *)(lVar11 + 0x58) & 0x3fU) & 1) != 0)) &&
       (0xe0 < (byte)param_5)) {
      DAT_14040a8ac = DAT_14040a8ac + 1;
      uVar7 = FUN_1400905d4(*(undefined4 *)(local_a8 + 200),param_6,0x3f800000);
      local_90 = *(undefined4 *)(param_1 + 0x48);
      local_8c = *(undefined4 *)(param_1 + 0x4c);
      bVar1 = *(byte *)(lVar11 + 0x60);
      local_80 = 0;
      local_7c = 0;
      uVar2 = *(undefined1 *)(lVar11 + 0x61);
      local_a0 = param_2;
      local_9c = param_3;
      uVar9 = FUN_1401b4b80();
      FUN_1402a70d8(uVar9,lVar10,bVar1 + uVar16 + 1,uVar2,&local_a0,&local_90,2,uVar7,0,&local_80,
                    param_7,0);
    }
  }
  return;
}


