void FUN_1400eaff4(longlong param_1,float param_2,float param_3,ulonglong param_4,uint param_5,
                  char param_6)

{
  byte bVar1;
  undefined1 uVar2;
  longlong *plVar3;
  char cVar4;
  int iVar5;
  uint uVar6;
  undefined4 uVar7;
  undefined8 uVar8;
  longlong lVar9;
  undefined8 uVar10;
  longlong *plVar11;
  int iVar12;
  int *piVar13;
  uint uVar14;
  float fVar15;
  longlong local_res8;
  undefined8 in_stack_ffffffffffffff28;
  undefined4 uVar16;
  float local_90;
  float local_8c;
  undefined4 local_80;
  undefined4 local_7c;
  float local_70;
  float local_6c;

  uVar16 = (undefined4)((ulonglong)in_stack_ffffffffffffff28 >> 0x20);
  iVar12 = (int)param_4;
  if (((*(char *)(*(longlong *)(param_1 + 8) + 0x125e) == '\0') && (iVar12 != 0)) &&
     (iVar12 != 0x10c0)) {
    uVar8 = FUN_1400a6ea0();
    uVar8 = FUN_1402a5bcc(uVar8,(longlong)iVar12 & 0xffff,0);
    lVar9 = FUN_1400a20d8();
    fVar15 = DAT_14040a8b0 + 2.0;
    piVar13 = (int *)((longlong)iVar12 * 0x378 + *(longlong *)(lVar9 + 8));
    DAT_14040a8b0 = fVar15;
    if (((((*piVar13 != 0x492) && (*piVar13 != 0x538)) &&
         ((uVar6 = piVar13[0x16], uVar6 != 0x1c &&
          ((*piVar13 != 0x210a || (*(char *)(*(longlong *)(param_1 + 8) + 0x1358) != '\x0f')))))) &&
        ((*piVar13 != 0x1f68 ||
         (cVar4 = FUN_1400f04bc(CONCAT71((int7)(int3)(param_4 >> 8),
                                         *(undefined1 *)(*(longlong *)(param_1 + 8) + 0x1358)),
                                *(undefined1 *)(*(longlong *)(param_1 + 8) + 0x12d0)), cVar4 == '\0'
         )))) && ((*piVar13 != 0x1bb2 ||
                  ((*(char *)(*(longlong *)(param_1 + 8) + 0x1358) == '\0' &&
                   ((cVar4 = *(char *)(*(longlong *)(param_1 + 8) + 0x12d0),
                    (cVar4 - 4U & 0xf3) != 0 || (cVar4 == '\x10')))))))) {
      uVar14 = 0;
      if ((uVar6 < 0x19) && ((0x1000090U >> (uVar6 & 0x1f) & 1) != 0)) {
        lVar9 = FUN_1400a2050();
        uVar14 = *(uint *)(lVar9 + 0x2ec) / 200 & 1;
        fVar15 = DAT_14040a8b0;
      }
      if ((*(char *)(*(longlong *)(param_1 + 8) + 0x130c) != '\0') && (iVar12 == 0x25a)) {
        uVar14 = uVar14 + 1;
      }
      if ((iVar12 == 0x1c84) && (param_6 == '\0')) {
        DAT_14040a8ac = DAT_14040a8ac + 1;
        uVar14 = 1;
      }
      lVar9 = *(longlong *)(param_1 + 8);
      if ((*(char *)(lVar9 + 0x12d0) == '\x04') &&
         ((((*(int *)(lVar9 + 0x1284) == 10 || (*(int *)(lVar9 + 0x1284) == 0x27)) &&
           ((*(byte *)(lVar9 + 0x1226) & 1) == 0)) &&
          (iVar5 = FUN_14008c41c(2), fVar15 = DAT_14040a8b0, iVar5 == 0)))) {
        uVar14 = 2;
      }
      param_2 = param_2 + *(float *)(*(longlong *)(param_1 + 8) + 0x12ac);
      if (fVar15 < 30.1209) {
        DAT_14040a8ac = DAT_14040a8ac - DAT_14040a8a8;
      }
      param_3 = param_3 + *(float *)(*(longlong *)(param_1 + 8) + 0x12b0);
      if ((piVar13[0x16] == 0x17 || piVar13[0x16] == 0x18) &&
         (param_3 = param_3 - *(float *)(param_1 + 0x4c) * 16.0, fVar15 < 121.862)) {
        DAT_14040a8ac = DAT_14040a8ac - DAT_14040a8a8;
      }
      uVar6 = param_5;
      if (piVar13[0x16] == 0xe) {
        uVar6 = *(uint *)(param_1 + 0x28);
      }
      if ((((uint)piVar13[0x16] < 0x28) &&
          ((0xc008500000U >> ((longlong)piVar13[0x16] & 0x3fU) & 1) != 0)) &&
         (0xe0 < (param_5 & 0xff))) {
        DAT_14040a8b0 = fVar15 + 282267.0;
        uVar10 = FUN_1400a20d8();
        local_res8 = FUN_140278860(uVar10,iVar12 + 1);
        uVar6 = FUN_1400905d4(*(undefined4 *)(local_res8 + 0xc4),param_5,0x3f800000);
      }
      if ((1 < *(int *)(param_1 + 0x3c)) && ((char)uVar6 == -1)) {
        uVar6 = 0xff00ff;
      }
      if ((piVar13[0x16] == 0x19) && (0xe0 < (param_5 & 0xff))) {
        uVar7 = FUN_1400d9bdc((int)(float)piVar13[0x43]);
        uVar6 = FUN_1400905d4(uVar7,uVar6,0x3f800000);
      }
      lVar9 = *(longlong *)(param_1 + 8);
      if ((*(int *)(lVar9 + 0x15e4) != 0) && (0xe0 < (uVar6 & 0xff))) {
        uVar6 = *(uint *)(lVar9 + 0x15ec);
      }
      for (plVar11 = *(longlong **)(lVar9 + 0x1600); plVar11 != *(longlong **)(lVar9 + 0x1608);
          plVar11 = plVar11 + 1) {
        plVar3 = (longlong *)*plVar11;
        if (*(int *)((longlong)plVar3 + 0x1c) == iVar12) {
          (**(code **)(*plVar3 + 0xb0))
                    (plVar3,param_2,param_3,param_4 & 0xffffffff,CONCAT44(uVar16,uVar6),param_6);
          DAT_14040a8ac = DAT_14040a8ac - ((int)DAT_14040a8a8 + (int)DAT_14040a8b0);
          return;
        }
      }
      local_80 = *(undefined4 *)(param_1 + 0x48);
      local_7c = *(undefined4 *)(param_1 + 0x4c);
      bVar1 = *(byte *)(piVar13 + 0x18);
      local_90 = 0.0;
      local_8c = 0.0;
      uVar2 = *(undefined1 *)((longlong)piVar13 + 0x61);
      local_70 = param_2;
      local_6c = param_3;
      uVar10 = FUN_1401b4b80();
      FUN_1402a70d8(uVar10,uVar8,bVar1 + uVar14,uVar2,&local_70,&local_80,2,uVar6,0,&local_90,
                    param_6,0);
      if ((((uint)piVar13[0x16] < 0x28) &&
          ((0xc008500000U >> ((longlong)piVar13[0x16] & 0x3fU) & 1) != 0)) &&
         (0xe0 < (param_5 & 0xff))) {
        uVar6 = FUN_1400905d4(*(undefined4 *)(local_res8 + 200),param_5,0x3f800000);
        if ((1 < *(int *)(param_1 + 0x3c)) && (0xe0 < (uVar6 & 0xff))) {
          uVar6 = 0xff00ff;
        }
        local_80 = *(undefined4 *)(param_1 + 0x48);
        local_7c = *(undefined4 *)(param_1 + 0x4c);
        bVar1 = *(byte *)(piVar13 + 0x18);
        local_70 = 0.0;
        local_6c = 0.0;
        uVar2 = *(undefined1 *)((longlong)piVar13 + 0x61);
        local_90 = param_2;
        local_8c = param_3;
        uVar10 = FUN_1401b4b80();
        FUN_1402a70d8(uVar10,uVar8,bVar1 + uVar14 + 1,uVar2,&local_90,&local_80,2,uVar6,0,&local_70,
                      param_6,0);
      }
    }
  }
  return;
}
