void FUN_140b03240(longlong param_1,uint param_2,int param_3,int param_4)

{
  int iVar1;
  char cVar2;
  ushort uVar3;
  undefined8 uVar4;
  longlong lVar5;
  longlong lVar6;
  float fVar7;
  float fVar8;
  undefined1 auStack_80 [104];
  
  uVar4 = FUN_140c9a690();
  lVar5 = FUN_140c9a6b0(uVar4,param_3,param_4);
  if (lVar5 != 0) {
    uVar4 = FUN_140c36220();
    lVar6 = FUN_140c35cf0(uVar4,param_2);
    if ((lVar6 != 0) &&
       (((iVar1 = *(int *)(lVar6 + 4), iVar1 == 7 || (iVar1 == 0x6c)) || (iVar1 == 0x18)))) {
      cVar2 = FUN_140af3b90(param_1);
      if (cVar2 != '\0') {
        uVar4 = FUN_14062cbe0(auStack_80,lVar6 + 0x140);
        FUN_140b05ec0(param_1,uVar4);
      }
      *(undefined1 *)(lVar5 + 0xb0) = 1;
      *(undefined1 *)(param_1 + 0x3278) = 2;
      uVar3 = FUN_140c6d720(lVar5);
      if ((uVar3 == param_2) &&
         ((FUN_140c744a0(lVar5,*(undefined4 *)(lVar6 + 0x164)), param_2 == 0x3ea ||
          (param_2 == 0x1eca)))) {
        fVar7 = (float)param_3 * 32.0 + 16.0;
        fVar8 = (float)param_4 * 32.0 + 16.0;
        lVar5 = FUN_140a61fc0();
        FUN_140fa71e0(lVar5 + 400,0x22,fVar7 - 10.0,fVar8,0x43340000,0,0,0);
        lVar5 = FUN_140a61fc0();
        FUN_140fa71e0(lVar5 + 400,0x22,fVar7 + 10.0,fVar8,0,0,0,0);
      }
      if (*(longlong *)(param_1 + 0x128) == 0) {
        *(uint *)(param_1 + 0x13c) = *(uint *)(param_1 + 0x13c) | 0x8000;
        *(uint *)(param_1 + 0x184) = param_2;
        *(int *)(param_1 + 0xd4) = param_3;
        *(int *)(param_1 + 0xd8) = param_4;
        if (*(int *)(lVar6 + 4) == 0x18) {
          *(uint *)(param_1 + 0x13c) = *(uint *)(param_1 + 0x13c) | 0x20000;
          *(undefined1 *)(param_1 + 0xe1) = 1;
          *(undefined1 *)(param_1 + 0x148) = 0;
          *(undefined1 *)(param_1 + 0x138) = 0;
        }
      }
    }
  }
  return;
}
