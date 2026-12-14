/* WARNING: Removing unreachable block (ram,0x000140255943) */
/* WARNING: Removing unreachable block (ram,0x000140255945) */
/* WARNING: Removing unreachable block (ram,0x0001402559b6) */
/* WARNING: Removing unreachable block (ram,0x0001402559c7) */
/* WARNING: Removing unreachable block (ram,0x0001402559d4) */
/* WARNING: Removing unreachable block (ram,0x0001402559eb) */
/* WARNING: Removing unreachable block (ram,0x000140255960) */
/* WARNING: Removing unreachable block (ram,0x000140255b45) */
/* WARNING: Removing unreachable block (ram,0x000140255b47) */
/* WARNING: Removing unreachable block (ram,0x000140255bd8) */
/* WARNING: Removing unreachable block (ram,0x000140255be9) */
/* WARNING: Removing unreachable block (ram,0x000140255b69) */
/* WARNING: Removing unreachable block (ram,0x000140255989) */
/* WARNING: Removing unreachable block (ram,0x000140255b93) */
/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */

void FUN_14025572c(longlong param_1,float param_2,float param_3)

{
  bool bVar1;
  longlong lVar2;
  undefined8 uVar3;
  int iVar4;
  int iVar5;
  float fVar6;
  float fVar7;
  
  param_2 = param_2 + *(float *)(param_1 + 0x134);
  param_3 = param_3 + *(float *)(param_1 + 0x138);
  fVar6 = floorf(param_2 + 0.5);
  fVar7 = floorf(param_3 + 0.5);
  *(float *)(param_1 + 0x134) = param_2 - fVar6;
  *(float *)(param_1 + 0x138) = param_3 - fVar7;
  if (fVar6 != 0.0) {
    iVar5 = -1;
    if (0.0 < fVar6) {
      iVar5 = 1;
    }
    _DAT_14040b938 = _DAT_14040b938 - ((int)DAT_14040b934 + (int)DAT_14040b93c);
    bVar1 = false;
    do {
      if (bVar1) break;
      fVar6 = fVar6 - (float)iVar5;
      _DAT_14040b938 = _DAT_14040b938 + 1;
      if (DAT_14040b93c < 62.7764) {
        _DAT_14040b938 = _DAT_14040b938 - DAT_14040b934;
      }
      iVar4 = (int)*(float *)(param_1 + 8) + iVar5;
      if (DAT_14040b93c < 170.284) {
        _DAT_14040b938 = _DAT_14040b938 - DAT_14040b934;
      }
      if ((iVar4 < 0) ||
         (lVar2 = FUN_1401b4bb8(),
         (float)*(int *)(lVar2 + 8) * 32.0 < (float)iVar4 + *(float *)(param_1 + 0x10))) {
        bVar1 = true;
      }
      else {
        uVar3 = FUN_1401b4bb8();
        FUN_14029fd34(uVar3);
        *(float *)(param_1 + 8) = (float)iVar5 + *(float *)(param_1 + 8);
      }
    } while (fVar6 != 0.0);
  }
  if (fVar7 != 0.0) {
    iVar5 = -1;
    if (0.0 < fVar7) {
      iVar5 = 1;
    }
    bVar1 = false;
    DAT_14040b93c = DAT_14040b93c + 150849.0 + 5.0;
    do {
      if (bVar1) {
        return;
      }
      fVar6 = (float)iVar5;
      fVar7 = fVar7 - fVar6;
      _DAT_14040b938 = _DAT_14040b938 + 1;
      iVar4 = (int)(fVar6 + *(float *)(param_1 + 0xc));
      if (DAT_14040b93c < 104.615) {
        _DAT_14040b938 = _DAT_14040b938 - DAT_14040b934;
      }
      if ((iVar4 < 0) ||
         (lVar2 = FUN_1401b4bb8(),
         (float)*(int *)(lVar2 + 0xc) * 32.0 < (float)iVar4 + *(float *)(param_1 + 0x14))) {
        DAT_14040b93c = DAT_14040b93c + 9.0;
        bVar1 = true;
      }
      else {
        uVar3 = FUN_1401b4bb8();
        FUN_14029fd34(uVar3);
        *(float *)(param_1 + 0xc) = fVar6 + *(float *)(param_1 + 0xc);
      }
    } while (fVar7 != 0.0);
  }
  return;
}
