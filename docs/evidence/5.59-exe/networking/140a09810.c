
/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */

void FUN_140a09810(longlong param_1)

{
  uint uVar1;
  code *pcVar2;
  char cVar3;
  uint uVar4;
  undefined4 uVar5;
  int iVar6;
  undefined8 uVar7;
  undefined8 uVar8;
  longlong lVar9;
  undefined1 auStack_88 [32];
  undefined8 uStack_68;
  undefined4 uStack_60;
  int aiStack_58 [2];
  longlong lStack_50;
  undefined8 uStack_40;
  longlong lStack_38;
  undefined8 uStack_30;
  undefined8 uStack_28;
  ulonglong uStack_20;
  ulonglong uStack_18;

  uStack_18 = _DAT_142221bc0 ^ (ulonglong)auStack_88;
  if (*(longlong *)(param_1 + 0x88) != 0) {
    if ((*(int *)(param_1 + 0xa4) == 0) ||
       (uVar1 = *(uint *)(param_1 + 0xa4), uVar4 = func_0x000140dca570(0), uVar4 <= uVar1)) {
      if ((*(int *)(param_1 + 0x98) != 0) &&
         (uVar1 = *(uint *)(param_1 + 0x98), uVar4 = func_0x000140dca570(0), uVar1 < uVar4)) {
        func_0x0001411a6300(&UNK_141cfdf38);
        func_0x000140d3cba0(&UNK_141cfdf50,0x1e);
        *(undefined4 *)(param_1 + 0xa0) = 4;
        *(undefined4 *)(param_1 + 0x98) = 0;
        *(undefined4 *)(param_1 + 0xf0) = 0;
        if (*(longlong *)(param_1 + 0x90) != 0) {
          func_0x0001412a1740();
        }
        *(undefined1 *)(param_1 + 0xcd) = 0;
        uVar7 = func_0x000140979750();
        uVar5 = func_0x000140dca5c0();
        uStack_28 = 0xb;
        uStack_20 = 0xf;
        lStack_38 = 0x6e6e6f6365526e4f;
        uStack_30 = 0x746365;
        uVar8 = func_0x000140b210d0();
        uStack_68 = 0;
        uStack_60 = uVar5;
        func_0x000141238cf0(uVar7,uVar8,30000,&lStack_38);
        if (0xf < uStack_20) {
          if ((0xfff < uStack_20 + 1) && (0x1f < (lStack_38 - *(longlong *)(lStack_38 + -8)) - 8U))
          {
            uStack_68 = 0;
            func_0x000141770bb8(0,0,0,0);
            pcVar2 = (code *)swi(3);
            (*pcVar2)();
            return;
          }
          thunk_FUN_1417db760();
        }
      }
      iVar6 = *(int *)(param_1 + 0xa0);
      if (((iVar6 != 4) && (iVar6 != 3)) && (iVar6 != 0)) {
        iVar6 = FUN_1412a2080(*(undefined8 *)(param_1 + 0x88),aiStack_58,0);
        while (0 < iVar6) {
          if (aiStack_58[0] == 1) {
            func_0x0001411a6480(&UNK_141cfdf00);
            *(undefined4 *)(param_1 + 0xa0) = 2;
            *(undefined **)(lStack_50 + 0x30) = &UNK_141cfdf18;
            *(undefined4 *)(param_1 + 0x98) = 0;
          }
          else if (aiStack_58[0] == 2) {
            if (*(char *)(param_1 + 0xcd) != '\0') {
              if ((*(int *)(param_1 + 0xa0) != 5) && (0 < *(int *)(param_1 + 0xf0))) {
                lVar9 = func_0x000140978910();
                func_0x000140b6ffa0(*(undefined8 *)(lVar9 + 0x1210),*(undefined4 *)(param_1 + 0x9c))
                ;
              }
              lVar9 = func_0x000140978910();
              func_0x000140b703a0(*(undefined8 *)(lVar9 + 0x1210),*(undefined4 *)(param_1 + 0x9c));
              cVar3 = func_0x000140d69c70();
              if (cVar3 == '\0') {
                lVar9 = func_0x000140978910();
                cVar3 = (**(code **)(**(longlong **)(lVar9 + 0xe80) + 0x38))();
                uVar7 = 2000;
                if (cVar3 != '\0') goto LAB_140a09abe;
              }
              else {
LAB_140a09abe:
                uVar7 = 15000;
              }
              func_0x000140a08d40(param_1,0,uVar7);
            }
            *(undefined8 *)(lStack_50 + 0x30) = 0;
            *(undefined4 *)(param_1 + 0xa0) = 3;
            if (*(longlong *)(param_1 + 0x90) != 0) {
              func_0x0001412a09a0(*(longlong *)(param_1 + 0x90),0);
              *(undefined8 *)(param_1 + 0x90) = 0;
            }
          }
          else if (aiStack_58[0] == 3) {
            if (*(int *)(param_1 + 0xa0) != 5) {
              FUN_140a092c0(param_1,aiStack_58);
            }
            func_0x0001412a08d0(uStack_40);
          }
          iVar6 = FUN_1412a2080(*(undefined8 *)(param_1 + 0x88),aiStack_58,0);
        }
      }
    }
    else {
      if (*(longlong *)(param_1 + 0x90) != 0) {
        func_0x0001412a09a0(*(longlong *)(param_1 + 0x90),0);
        *(undefined8 *)(param_1 + 0x90) = 0;
      }
      func_0x0001412a0630(*(undefined8 *)(param_1 + 0x88));
      *(undefined8 *)(param_1 + 0x88) = 0;
      *(undefined8 *)(param_1 + 0xa0) = 0;
      *(undefined1 *)(param_1 + 0xcd) = 0;
      *(undefined4 *)(param_1 + 0xf0) = 0;
    }
  }
  func_0x00014175e520(uStack_18 ^ (ulonglong)auStack_88);
  return;
}
