
longlong *
FUN_14006f720(longlong *param_1,ulonglong param_2,longlong param_3,undefined4 param_4,
             undefined4 param_5)

{
  short *psVar1;
  ulonglong uVar2;
  byte bVar3;
  DWORD DVar4;
  uint uVar5;
  longlong *plVar6;
  longlong lVar7;
  short *psVar8;

  if ((param_2 < 0x1000) && (plVar6 = (longlong *)FUN_14006e66c(0x2b38), plVar6 != (longlong *)0x0))
  {
    FUN_1402cbb80(plVar6,0,0x2b38);
    lVar7 = FUN_14006e66c(param_2 * 0x1e8);
    plVar6[8] = lVar7;
    if (lVar7 != 0) {
      FUN_1402cbb80(lVar7,0,param_2 * 0x1e8);
      if ((param_1 == (longlong *)0x0) || ((*param_1 == 0 && (param_1[1] == 0)))) {
        bVar3 = 3;
      }
      else {
        bVar3 = FUN_140071704(param_1);
      }
      if ((bVar3 & 1) == 0) {
        lVar7 = -1;
      }
      else {
        lVar7 = FUN_140070234(param_1,1);
      }
      *plVar6 = lVar7;
      if ((bVar3 & 2) == 0) {
        lVar7 = -1;
      }
      else {
        lVar7 = FUN_140070234(param_1,2);
      }
      plVar6[1] = lVar7;
      if (*plVar6 != -1) {
        FUN_14007473c(*plVar6,1,1);
        FUN_14007473c(*plVar6,2,1);
        FUN_14007473c(*plVar6,3,0x40000);
        lVar7 = *plVar6;
LAB_14006f8a1:
        FUN_14007473c(lVar7,4,0x40000);
        if (param_1 != (longlong *)0x0) {
          lVar7 = param_1[1];
          plVar6[2] = *param_1;
          plVar6[3] = lVar7;
          plVar6[4] = param_1[2];
        }
        if (param_3 - 1U < 0xff) {
          if (param_3 == 0) {
            param_3 = 1;
          }
        }
        else {
          param_3 = 0xff;
        }
        *(int *)(plVar6 + 7) = (int)plVar6;
        DVar4 = timeGetTime();
        uVar5 = DVar4 + (int)plVar6[7];
        *(uint *)(plVar6 + 7) = uVar5 * 0x10000 | uVar5 >> 0x10;
        *(undefined4 *)((longlong)plVar6 + 0x2c) = param_5;
        plVar6[10] = param_3;
        *(undefined4 *)(plVar6 + 5) = param_4;
        *(undefined4 *)(plVar6 + 6) = 0;
        *(undefined4 *)((longlong)plVar6 + 0x3c) = 0;
        *(undefined4 *)((longlong)plVar6 + 0x34) = 0x578;
        plVar6[9] = param_2;
        plVar6[0xd1] = 0;
        plVar6[0x154] = 0;
        plVar6[0x155] = 0;
        *(undefined2 *)((longlong)plVar6 + 0x2ae4) = 0;
        plVar6[0x55d] = 0;
        *(undefined4 *)(plVar6 + 0x55a) = 0;
        *(undefined4 *)((longlong)plVar6 + 0x2ad4) = 0;
        *(undefined4 *)(plVar6 + 0x55b) = 0;
        *(undefined4 *)((longlong)plVar6 + 0x2adc) = 0;
        plVar6[0x55e] = 0;
        plVar6[0x55f] = 0;
        plVar6[0x560] = 0;
        plVar6[0x562] = 0;
        plVar6[0x563] = 0;
        plVar6[0x564] = 0xfff;
        plVar6[0x565] = 0x2000000;
        plVar6[0x566] = 0x2000000;
        plVar6[0x156] = 0;
        plVar6[0x157] = 0;
        plVar6[0x158] = 0;
        plVar6[0x159] = 0;
        plVar6[0x561] = 0;
        FUN_1400702d4(plVar6 + 0xc);
        uVar2 = plVar6[8];
        if (plVar6[9] * 0x1e8 + uVar2 <= uVar2) {
          return plVar6;
        }
        psVar8 = (short *)(uVar2 + 0x1a);
        do {
          *(longlong **)(psVar8 + -5) = plVar6;
          lVar7 = (longlong)psVar8 + (-0x1a - plVar6[8]);
          psVar8[3] = -1;
          psVar8[0x13] = 0;
          psVar8[0x14] = 0;
          psVar8[0x15] = 0;
          psVar8[0x16] = 0;
          lVar7 = SUB168(SEXT816(-0x79b47582192e29f7) * SEXT816(lVar7),8) + lVar7;
          *psVar8 = (short)((ulonglong)lVar7 >> 8) - (short)(lVar7 >> 0x3f);
          FUN_1400702d4(psVar8 + 0x6b);
          FUN_1400702d4(psVar8 + 0x73);
          FUN_1400702d4(psVar8 + 0x7b);
          FUN_1400702d4(psVar8 + 0x83);
          FUN_1400702d4(psVar8 + 0x8b);
          FUN_1400702d4(psVar8 + 0x93);
          FUN_140070964(psVar8 + -0xd);
          psVar1 = psVar8 + 0xe7;
          psVar8 = psVar8 + 0xf4;
        } while (psVar1 < (short *)(plVar6[9] * 0x1e8 + plVar6[8]));
        return plVar6;
      }
      if (lVar7 != -1) {
        FUN_14007473c(lVar7,1,1);
        FUN_14007473c(plVar6[1],2,1);
        FUN_14007473c(plVar6[1],3,0x40000);
        lVar7 = plVar6[1];
        goto LAB_14006f8a1;
      }
      _free_base(plVar6[8]);
    }
    _free_base(plVar6);
  }
  return (longlong *)0x0;
}
