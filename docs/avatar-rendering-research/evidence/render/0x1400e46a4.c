
void FUN_1400e46a4(longlong param_1,undefined4 param_2,float param_3,int param_4,uint param_5,
                  undefined1 param_6)

{
  undefined1 uVar1;
  byte bVar2;
  longlong *plVar3;
  bool bVar4;
  undefined4 uVar5;
  int iVar6;
  undefined8 uVar7;
  longlong lVar8;
  undefined8 uVar9;
  longlong *plVar10;
  ulonglong uVar11;
  ulonglong uVar12;
  float fVar13;
  undefined4 local_88;
  float local_84;
  float local_78;
  float local_74;
  undefined4 local_68;
  float local_64;
  
  uVar12 = 0;
  if ((*(char *)(*(longlong *)(param_1 + 8) + 0x125e) == '\0') && (param_4 != 0)) {
    bVar4 = false;
    DAT_14040a8ac = DAT_14040a8ac + 1;
    lVar8 = *(longlong *)(param_1 + 8);
    plVar10 = *(longlong **)(lVar8 + 0x1600);
    uVar11 = (*(longlong *)(lVar8 + 0x1608) - (longlong)plVar10) + 7U >> 3;
    if (*(longlong **)(lVar8 + 0x1608) < plVar10) {
      uVar11 = uVar12;
    }
    if (uVar11 != 0) {
      do {
        plVar3 = (longlong *)*plVar10;
        DAT_14040a8ac = DAT_14040a8ac + 0x5a;
        if (*(int *)((longlong)plVar3 + 0x1c) == param_4) {
          (**(code **)(*plVar3 + 0x68))(plVar3,param_2,param_3,param_4,param_5,param_6);
          bVar4 = true;
          DAT_14040a8ac = DAT_14040a8ac + 0x18;
        }
        plVar10 = plVar10 + 1;
        uVar12 = uVar12 + 1;
      } while (uVar12 != uVar11);
      if (bVar4) {
        return;
      }
    }
    uVar7 = FUN_1400a6ea0();
    uVar7 = FUN_1402a5bcc(uVar7,(longlong)param_4 & 0xffff,0);
    lVar8 = FUN_1400a20d8();
    lVar8 = (longlong)param_4 * 0x378 + *(longlong *)(lVar8 + 8);
    if ((lVar8 != 0) && ((*(ushort *)(lVar8 + 0x72) >> 0xd & 1) != 0)) {
      if ((*(int *)(lVar8 + 0x58) == 0x19) && (0xe0 < (param_5 & 0xff))) {
        uVar5 = FUN_1400d9bdc((int)(float)*(int *)(lVar8 + 0x10c));
        param_5 = FUN_1400905d4(uVar5,param_5,0x3f800000);
      }
      if ((*(int *)(*(longlong *)(param_1 + 8) + 0x15e4) != 0) && (0xe0 < (param_5 & 0xff))) {
        DAT_14040a8ac = DAT_14040a8ac - ((int)DAT_14040a8a8 + (int)DAT_14040a8b0);
        param_5 = *(uint *)(*(longlong *)(param_1 + 8) + 0x15ec);
      }
      if (param_4 == 0x7a6) {
        DAT_14040a8ac = DAT_14040a8ac + 0x61;
        if ((param_5 & 0xff) < 0xe1) {
          return;
        }
        local_88 = 0;
        local_74 = *(float *)(param_1 + 0x4c);
        local_84 = 0.0;
        param_3 = param_3 - *(float *)(param_1 + 0x4c) * 16.0;
        local_78 = *(float *)(param_1 + 0x48);
        local_68 = param_2;
        local_64 = param_3;
        fVar13 = (float)FUN_14009045c(4000);
        uVar1 = *(undefined1 *)(lVar8 + 0x61);
        bVar2 = *(byte *)(lVar8 + 0x60);
        uVar9 = FUN_1401b4b80();
        FUN_1402a70d8(uVar9,uVar7,bVar2 + 1,uVar1,&local_68,&local_78,1,param_5,fVar13 * 10.0 + 5.0,
                      &local_88,param_6,0);
        local_78 = *(float *)(param_1 + 0x48) * 1.3;
        local_68 = 0;
        local_64 = 0.0;
        local_74 = *(float *)(param_1 + 0x4c) * 1.3;
        local_88 = param_2;
        local_84 = param_3;
        uVar9 = FUN_1400a2050();
        uVar5 = FUN_1400077e8(uVar9);
        iVar6 = FUN_140008a88(uVar5);
        fVar13 = (float)FUN_140091658(4000,iVar6 + 100);
        uVar1 = *(undefined1 *)(lVar8 + 0x61);
        bVar2 = *(byte *)(lVar8 + 0x60);
        fVar13 = fVar13 * 10.0 + 5.0;
        uVar9 = FUN_1401b4b80();
        param_5 = 0xffffff80;
        uVar5 = 1;
      }
      else {
        local_78 = *(float *)(param_1 + 0x48);
        local_74 = *(float *)(param_1 + 0x4c);
        local_68 = 0;
        local_64 = 0.0;
        uVar1 = *(undefined1 *)(lVar8 + 0x61);
        bVar2 = *(byte *)(lVar8 + 0x60);
        local_88 = param_2;
        local_84 = param_3;
        uVar9 = FUN_1401b4b80();
        fVar13 = 0.0;
        uVar5 = 2;
      }
      FUN_1402a70d8(uVar9,uVar7,bVar2 + 1,uVar1,&local_88,&local_78,uVar5,param_5,fVar13,&local_68,
                    param_6,0);
    }
  }
  return;
}


