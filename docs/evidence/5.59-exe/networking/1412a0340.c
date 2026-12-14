
longlong *
FUN_1412a0340(longlong *param_1,ulonglong param_2,longlong param_3,undefined4 param_4,
             undefined4 param_5)

{
  int iVar1;
  uint uVar2;
  longlong *plVar3;
  longlong lVar4;
  ulonglong uVar5;

  if ((param_2 < 0x1000) &&
     (plVar3 = (longlong *)func_0x00014129e980(0x2b10), plVar3 != (longlong *)0x0)) {
    func_0x00014196de90(plVar3,0,0x2b10);
    lVar4 = func_0x00014129e980(param_2 * 0x1c8);
    plVar3[5] = lVar4;
    if (lVar4 != 0) {
      func_0x00014196de90(lVar4,0,param_2 * 0x1c8);
      lVar4 = func_0x0001412a4f70(2);
      *plVar3 = lVar4;
      if ((lVar4 != -1) &&
         ((param_1 == (longlong *)0x0 || (iVar1 = func_0x0001412a4e40(lVar4,param_1), -1 < iVar1))))
      {
        func_0x0001412a5280(*plVar3,1,1);
        func_0x0001412a5280(*plVar3,2,1);
        func_0x0001412a5280(*plVar3,3,0x40000);
        func_0x0001412a5280(*plVar3,4,0x40000);
        if ((param_1 != (longlong *)0x0) &&
           (iVar1 = func_0x0001412a4fa0(*plVar3,plVar3 + 1), iVar1 < 0)) {
          plVar3[1] = *param_1;
        }
        if (param_3 - 1U < 0xff) {
          if (param_3 == 0) {
            param_3 = 1;
          }
        }
        else {
          param_3 = 0xff;
        }
        *(int *)(plVar3 + 4) = (int)plVar3;
        iVar1 = func_0x0001412a4d10();
        plVar3[7] = param_3;
        uVar2 = iVar1 + (int)plVar3;
        *(undefined4 *)(plVar3 + 2) = param_4;
        *(uint *)(plVar3 + 4) = uVar2 >> 0x10 | uVar2 * 0x10000;
        *(undefined4 *)((longlong)plVar3 + 0x14) = param_5;
        *(undefined4 *)(plVar3 + 3) = 0;
        *(undefined4 *)((longlong)plVar3 + 0x24) = 0;
        *(undefined4 *)((longlong)plVar3 + 0x1c) = 0x570;
        plVar3[6] = param_2;
        plVar3[0xce] = 0;
        plVar3[0x151] = 0;
        plVar3[0x152] = 0;
        *(undefined4 *)(plVar3 + 0x557) = 0;
        *(undefined2 *)((longlong)plVar3 + 0x2abc) = 0;
        plVar3[0x558] = 0;
        plVar3[0x559] = 0;
        plVar3[0x55a] = 0;
        plVar3[0x55b] = 0;
        *(undefined4 *)(plVar3 + 0xb) = 0;
        plVar3[0x55d] = 0;
        plVar3[0x55e] = 0;
        plVar3[0x55f] = 0xfff;
        plVar3[0x560] = 0x2000000;
        plVar3[0x561] = 0x2000000;
        plVar3[0x153] = 0;
        plVar3[0x154] = 0;
        plVar3[0x155] = 0;
        plVar3[0x156] = 0;
        plVar3[0x55c] = 0;
        func_0x0001412a0700(plVar3 + 9);
        uVar5 = plVar3[5];
        if (uVar5 < plVar3[6] * 0x1c8 + uVar5) {
          do {
            *(longlong **)(uVar5 + 0x10) = plVar3;
            lVar4 = plVar3[5];
            *(undefined2 *)(uVar5 + 0x20) = 0xffff;
            *(undefined8 *)(uVar5 + 0x30) = 0;
            *(short *)(uVar5 + 0x1a) = (short)((longlong)(uVar5 - lVar4) / 0x1c8);
            func_0x0001412a0700(uVar5 + 0xe0);
            func_0x0001412a0700(uVar5 + 0xf0);
            func_0x0001412a0700(uVar5 + 0x110);
            func_0x0001412a0700(uVar5 + 0x100);
            func_0x0001412a0700(uVar5 + 0x120);
            func_0x0001412a1740(uVar5);
            uVar5 = uVar5 + 0x1c8;
          } while (uVar5 < (ulonglong)(plVar3[6] * 0x1c8 + plVar3[5]));
          return plVar3;
        }
        return plVar3;
      }
      if (*plVar3 != -1) {
        func_0x0001412a4f90();
      }
      func_0x00014129e910(plVar3[5]);
    }
    func_0x00014129e910(plVar3);
  }
  return (longlong *)0x0;
}
