
undefined8 FUN_1412a2080(undefined8 *param_1,int *param_2,int param_3)

{
  int iVar1;
  uint uVar2;
  int iVar3;
  uint uVar4;
  uint auStackX_10 [2];
  undefined8 uStack_28;
  undefined8 *puStack_20;

  if (param_2 != (int *)0x0) {
    *param_2 = 0;
    param_2[2] = 0;
    param_2[3] = 0;
    param_2[6] = 0;
    param_2[7] = 0;
    iVar1 = func_0x0001412a2ab0();
    if (iVar1 == -1) {
      return 0xffffffff;
    }
    if (iVar1 == 1) {
      return 1;
    }
  }
  iVar1 = func_0x0001412a5510();
  *(int *)(param_1 + 8) = iVar1;
  param_3 = param_3 + iVar1;
  do {
    uVar2 = iVar1 - *(int *)(param_1 + 3);
    uVar4 = *(int *)(param_1 + 3) - iVar1;
    if (uVar2 < 86400000) {
      uVar4 = uVar2;
    }
    if (999 < uVar4) {
      func_0x00014129fc20(param_1);
    }
    iVar1 = func_0x0001412a4430(param_1,param_2,1);
    if (iVar1 == -1) {
      return 0xffffffff;
    }
    if (iVar1 == 1) {
      return 1;
    }
    iVar1 = 0;
    do {
      uStack_28 = 0x1000;
      puStack_20 = param_1 + 0x157;
      iVar3 = func_0x0001412a50b0(*param_1,param_1 + 0x557,&uStack_28,1);
      if (iVar3 != -2) {
        if (iVar3 < 0) {
          return 0xffffffff;
        }
        if (iVar3 == 0) break;
        *(int *)(param_1 + 0x55b) = *(int *)(param_1 + 0x55b) + iVar3;
        *(int *)((longlong)param_1 + 0x2adc) = *(int *)((longlong)param_1 + 0x2adc) + 1;
        param_1[0x558] = param_1 + 0x157;
        param_1[0x559] = (longlong)iVar3;
        if ((code *)param_1[0x55c] != (code *)0x0) {
          iVar3 = (*(code *)param_1[0x55c])(param_1,param_2);
          if (iVar3 == -1) {
            return 0xffffffff;
          }
          if (iVar3 == 1) {
            if ((param_2 != (int *)0x0) && (*param_2 != 0)) {
              return 1;
            }
            goto LAB_1412a21d3;
          }
        }
        iVar3 = func_0x0001412a3320(param_1,param_2);
        if (iVar3 == -1) {
          return 0xffffffff;
        }
        if (iVar3 == 1) {
          return 1;
        }
      }
LAB_1412a21d3:
      iVar1 = iVar1 + 1;
    } while (iVar1 < 0x100);
    iVar1 = func_0x0001412a4430(param_1,param_2,1);
    if (iVar1 == -1) {
      return 0xffffffff;
    }
    if (iVar1 == 1) {
      return 1;
    }
    if (param_2 != (int *)0x0) {
      iVar1 = func_0x0001412a2ab0(param_1,param_2);
      if (iVar1 == -1) {
        return 0xffffffff;
      }
      if (iVar1 == 1) {
        return 1;
      }
    }
    if ((uint)(*(int *)(param_1 + 8) - param_3) < 86400000) {
      return 0;
    }
    do {
      iVar1 = func_0x0001412a5510();
      *(int *)(param_1 + 8) = iVar1;
      if ((uint)(iVar1 - param_3) < 86400000) {
        return 0;
      }
      auStackX_10[0] = 6;
      uVar4 = iVar1 - param_3;
      if ((uint)(param_3 - iVar1) < 86400000) {
        uVar4 = param_3 - iVar1;
      }
      iVar1 = func_0x0001412a53b0(*param_1,auStackX_10,uVar4);
      if (iVar1 != 0) {
        return 0xffffffff;
      }
    } while ((auStackX_10[0] & 4) != 0);
    iVar1 = func_0x0001412a5510();
    *(int *)(param_1 + 8) = iVar1;
    if ((auStackX_10[0] & 2) == 0) {
      return 0;
    }
  } while( true );
}
