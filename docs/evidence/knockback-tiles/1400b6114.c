void FUN_1400b6114(longlong param_1,int param_2)

{
  float fVar1;
  float fVar2;
  longlong lVar3;
  longlong lVar4;
  
  if (*(char *)(param_1 + 0x1294) != '\x06') {
    *(undefined4 *)(param_1 + 0x129c) = 0;
    *(int *)(param_1 + 0x1298) = param_2;
    *(undefined1 *)(param_1 + 0x1294) = 3;
    if (param_2 == 1) {
      FUN_1400b6204(param_1,400,0x8080ffff);
      if (*(char *)(param_1 + 0x1266) == '\0') {
        lVar4 = 8;
        do {
          fVar1 = *(float *)(param_1 + 0x1244);
          fVar2 = *(float *)(param_1 + 0x124c);
          lVar3 = FUN_1401b4b9c();
          FUN_14019a410(lVar3 + 200,9,*(undefined4 *)(param_1 + 0x1230),(fVar1 + fVar2) * 0.5,0,
                        0x3f800000,0,0);
          lVar4 = lVar4 + -1;
        } while (lVar4 != 0);
      }
    }
    else {
      FUN_1400b6204(param_1,400,0x8080ffff);
    }
  }
  return;
}
