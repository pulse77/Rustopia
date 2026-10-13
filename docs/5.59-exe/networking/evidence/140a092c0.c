
/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */

void FUN_140a092c0(longlong param_1,longlong param_2)

{
  code *pcVar1;
  char cVar2;
  undefined4 uVar3;
  undefined8 *puVar4;
  undefined8 *puVar5;
  undefined4 *puVar6;
  undefined8 uVar7;
  longlong lVar8;
  undefined8 uVar9;
  undefined1 auStack_3a8 [32];
  undefined1 *puStack_388;
  undefined8 uStack_378;
  longlong *plStack_370;
  undefined *puStack_368;
  undefined8 uStack_360;
  ulonglong auStack_358 [7];
  ulonglong uStack_320;
  longlong lStack_318;
  undefined8 uStack_310;
  undefined4 auStack_2f8 [8];
  undefined8 uStack_2d8;
  undefined8 uStack_2d0;
  undefined8 uStack_2c8;
  undefined8 uStack_2c0;
  undefined8 uStack_2b8;
  undefined8 uStack_2b0;
  undefined4 auStack_2a8 [8];
  undefined8 uStack_288;
  undefined8 uStack_280;
  undefined8 uStack_278;
  undefined8 uStack_270;
  undefined8 uStack_268;
  undefined8 uStack_260;
  undefined1 auStack_258 [80];
  undefined1 auStack_208 [480];
  ulonglong uStack_28;

  uStack_28 = _DAT_142221bc0 ^ (ulonglong)auStack_3a8;
  uVar3 = func_0x000140c39930(*(undefined8 *)(param_2 + 0x18));
  switch(uVar3) {
  case 1:
    cVar2 = func_0x000142c8296b();
    if (cVar2 == '\0') {
      uVar7 = func_0x000140a0aaa0();
      func_0x00014196de90(uVar7,0,0x7fffffff);
      puVar4 = (undefined8 *)func_0x000140c7f370();
      puVar5 = (undefined8 *)func_0x000140c750d0();
      uVar7 = puVar4[1];
      *puVar5 = *puVar4;
      puVar5[1] = uVar7;
      uVar7 = puVar4[3];
      puVar5[2] = puVar4[2];
      puVar5[3] = uVar7;
      uVar7 = puVar4[5];
      puVar5[4] = puVar4[4];
      puVar5[5] = uVar7;
      puVar5[6] = puVar4[6];
      puVar6 = (undefined4 *)func_0x00014175e5f8(0x28);
      do {
        *puVar6 = 0x7fffffff;
        puVar6 = puVar6 + 1;
      } while( true );
    }
    if (*(int *)(param_1 + 0xf0) != 0) {
      uVar7 = func_0x000140978910();
      auStack_358[2] = 0xb;
      auStack_358[3] = 0xf;
      auStack_358[0] = 0x6e5f64696b6e6174;
      auStack_358[1] = 0x656d61;
      lVar8 = func_0x00014097a2d0(uVar7,auStack_358);
      lStack_318 = lVar8 + 0x20;
      if (0xf < *(ulonglong *)(lVar8 + 0x38)) {
        lStack_318 = *(longlong *)(lVar8 + 0x20);
      }
      uStack_310 = *(undefined8 *)(lVar8 + 0x30);
      uStack_378 = 0xd;
      plStack_370 = &lStack_318;
      puStack_368 = &UNK_141cfde50;
      uStack_360 = 0x10;
      func_0x00014128e690(auStack_358 + 4,&puStack_368,&uStack_378);
      if (0xf < auStack_358[3]) {
        if ((0xfff < auStack_358[3] + 1) &&
           (0x1f < (auStack_358[0] - *(longlong *)(auStack_358[0] - 8)) - 8))
        goto code_r0x000140a097a6;
        thunk_FUN_1417db760();
      }
      auStack_358[2] = 0;
      auStack_358[3] = 0xf;
      auStack_358[0] = auStack_358[0] & 0xffffffffffffff00;
      uVar7 = func_0x000140614a80(&lStack_318,auStack_358 + 4);
      func_0x000140d3cc80(uVar7);
      if (0xf < uStack_320) {
        if ((0xfff < uStack_320 + 1) &&
           (0x1f < (auStack_358[4] - *(longlong *)(auStack_358[4] + -8)) - 8))
        goto code_r0x000140a097bb;
        thunk_FUN_1417db760();
      }
    }
    uVar7 = *(undefined8 *)(param_2 + 8);
    uVar9 = (**(code **)(**(longlong **)(param_1 + 0xf8) + 8))
                      (*(longlong **)(param_1 + 0xf8),auStack_358 + 4,param_1);
    func_0x000140c3c8a0(2,uVar9,uVar7);
    if (0xf < uStack_320) {
      if ((0xfff < uStack_320 + 1) &&
         (0x1f < (auStack_358[4] - *(longlong *)(auStack_358[4] + -8)) - 8)) {
        puStack_388 = (undefined1 *)0x0;
        func_0x000141770bb8(0,0,0,0);
        pcVar1 = (code *)swi(3);
        (*pcVar1)();
        return;
      }
      thunk_FUN_1417db760();
    }
    break;
  default:
    func_0x0001411a6480(&UNK_141cfdea0,uVar3);
    break;
  case 3:
    uVar7 = func_0x000140b210d0();
    uVar9 = func_0x000140c3b650(*(undefined8 *)(param_2 + 0x18));
    func_0x000140b33e20(uVar7,uVar9);
    break;
  case 4:
    lVar8 = func_0x000140c3b450(*(undefined8 *)(param_2 + 0x18));
    if (lVar8 == 0) {
      func_0x0001411a6480(&UNK_141cfde68);
    }
    else {
      uVar7 = func_0x000140b210d0();
      func_0x000140b374d0(uVar7,lVar8);
    }
    break;
  case 5:
    uVar7 = func_0x000140c3b650(*(undefined8 *)(param_2 + 0x18));
    uVar7 = func_0x000140614b40(auStack_358,uVar7);
    uStack_280 = 0;
    uStack_278 = 0;
    uStack_270 = 0xf;
    uStack_288 = 0;
    uStack_268 = 0;
    uStack_260 = 0;
    auStack_2a8[0] = 0;
    func_0x000141276d70(auStack_2a8,uVar7);
    uStack_2d0 = 0;
    uStack_2c8 = 0;
    uStack_2c0 = 0xf;
    uStack_2d8 = 0;
    uStack_2b8 = 0;
    uStack_2b0 = 0;
    auStack_2f8[0] = 0;
    func_0x000141277040(auStack_2f8,uVar3);
    puStack_388 = &SUB_1412748a0;
    func_0x00014175e578(auStack_258,0x50,7,&UNK_1409740c0);
    func_0x000141274930(auStack_258,auStack_2f8);
    func_0x000141274930(auStack_208,auStack_2a8);
    func_0x0001412748a0(auStack_2f8);
    func_0x0001412748a0(auStack_2a8);
    if (0xf < auStack_358[3]) {
      if ((0xfff < auStack_358[3] + 1) &&
         (0x1f < (auStack_358[0] - *(longlong *)(auStack_358[0] - 8)) - 8)) {
        puStack_388 = (undefined1 *)0x0;
        func_0x000141770bb8(0,0,0,0);
code_r0x000140a097a6:
        puStack_388 = (undefined1 *)0x0;
        func_0x000141770bb8(0,0,0,0);
code_r0x000140a097bb:
        puStack_388 = (undefined1 *)0x0;
        func_0x000141770bb8(0,0,0,0);
        pcVar1 = (code *)swi(3);
        (*pcVar1)();
        return;
      }
      thunk_FUN_1417db760();
    }
    auStack_358[2] = 0;
    auStack_358[3] = 0xf;
    auStack_358[0] = auStack_358[0] & 0xffffffffffffff00;
    func_0x000140976500(*(undefined8 *)(param_1 + 0x30),auStack_258);
    func_0x00014175dd14(auStack_258,0x50,7,&SUB_1412748a0);
    break;
  case 6:
    lVar8 = func_0x000140978910();
    uVar7 = *(undefined8 *)(lVar8 + 0x1210);
    uVar9 = func_0x000140c3b650(*(undefined8 *)(param_2 + 0x18));
    func_0x000140b6c8f0(uVar7,uVar9);
    break;
  case 7:
    func_0x0001411a6480(&UNK_141cfde80);
    break;
  case 9:
    func_0x000141056910(*(longlong *)(*(longlong *)(param_2 + 0x18) + 0x10) + 4,
                        *(int *)(*(longlong *)(param_2 + 0x18) + 0x18) + -4);
    break;
  case 10:
    func_0x0001410561d0(*(longlong *)(*(longlong *)(param_2 + 0x18) + 0x10) + 4,
                        *(int *)(*(longlong *)(param_2 + 0x18) + 0x18) + -4);
  }
  func_0x00014175e520(uStack_28 ^ (ulonglong)auStack_3a8);
  return;
}
