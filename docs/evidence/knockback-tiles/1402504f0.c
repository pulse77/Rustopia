void FUN_1402504f0(longlong param_1,uint param_2,int param_3,int param_4)

{
  char cVar1;
  ushort uVar2;
  undefined8 uVar3;
  longlong lVar4;
  longlong lVar5;
  float fVar6;
  float fVar7;
  undefined1 local_70 [16];
  undefined8 local_60;
  undefined8 local_58;
  
  uVar3 = FUN_1401b4bb8();
  lVar4 = FUN_14029f354(uVar3,param_3,param_4);
  if (lVar4 != 0) {
    uVar3 = FUN_1400a20d8();
    lVar5 = FUN_140278860(uVar3,param_2);
    if ((lVar5 != 0) &&
       (((*(int *)(lVar5 + 4) == 7 || (*(int *)(lVar5 + 4) == 0x6c)) ||
        (*(int *)(lVar5 + 4) == 0x18)))) {
      cVar1 = FUN_14024677c(param_1);
      if (cVar1 != '\0') {
        local_60 = 0;
        local_58 = 0xf;
        local_70[0] = 0;
        FUN_140004d38(local_70,lVar5 + 0xe8,0,0xffffffffffffffff);
        FUN_1402448a4(param_1,local_70);
      }
      *(undefined1 *)(lVar4 + 0x4c) = 1;
      *(undefined1 *)(param_1 + 0x19a8) = 2;
      uVar2 = FUN_140292ca0(lVar4);
      if (uVar2 == param_2) {
        FUN_140292ab0(lVar4,*(undefined4 *)(lVar5 + 0x10c));
        if ((param_2 == 0x3ea) || (param_2 == 0x1eca)) {
          lVar4 = FUN_1401b4b9c();
          fVar6 = (float)param_3 * 32.0 + 16.0;
          fVar7 = (float)param_4 * 32.0 + 16.0;
          FUN_14019a410(lVar4 + 200,0x22,fVar6 - 10.0,fVar7,0x43340000,0,0,0);
          lVar4 = FUN_1401b4b9c();
          FUN_14019a410(lVar4 + 200,0x22,fVar6 + 10.0,fVar7,0,0,0,0);
        }
      }
      if (*(longlong *)(param_1 + 0x1c8) == 0) {
        *(uint *)(param_1 + 0x1dc) = *(uint *)(param_1 + 0x1dc) | 0x8000;
        *(uint *)(param_1 + 0x224) = param_2;
        *(int *)(param_1 + 0x178) = param_3;
        if (DAT_14040b7b0 < 34.1596) {
          DAT_14040b7ac = DAT_14040b7ac - DAT_14040b7a8;
        }
        *(int *)(param_1 + 0x17c) = param_4;
        if (*(int *)(lVar5 + 4) == 0x18) {
          if (*(longlong *)(param_1 + 0x1c8) == 0) {
            *(uint *)(param_1 + 0x1dc) = *(uint *)(param_1 + 0x1dc) | 0x20000;
          }
          if (DAT_14040b7b0 < 78.2448) {
            DAT_14040b7ac = DAT_14040b7ac - DAT_14040b7a8;
          }
          *(undefined1 *)(param_1 + 0x185) = 1;
          DAT_14040b7b0 = DAT_14040b7b0 + 6.0;
          *(undefined1 *)(param_1 + 0x1e8) = 0;
          *(undefined1 *)(param_1 + 0x1d8) = 0;
        }
      }
    }
  }
  return;
}
