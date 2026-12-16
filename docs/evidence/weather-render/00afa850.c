
/* WARNING: Removing unreachable block (ram,0x00afa948) */
/* Background_Clouds::SortClouds() */

void __thiscall Background_Clouds::SortClouds(Background_Clouds *this)

{
  ulong uVar1;
  undefined8 *puVar2;
  float *pfVar3;
  bool bVar4;
  bool bVar5;
  undefined8 *puVar6;
  uint uVar7;
  long lVar8;
  long lVar9;
  ulong uVar10;
  ulong uVar11;
  undefined8 uVar12;
  undefined8 uVar13;
  undefined8 uVar14;
  undefined8 uVar15;
  undefined4 local_34;
  undefined4 uStack_30;
  
  if (*(long *)(this + 0x88) == 0) {
                    /* try { // try from 00afa93c to 00bfa94f has its CatchHandler @ 00afea7c */
    return;
  }
  uVar7 = 0;
  bVar5 = true;
                    /* try { // try from 00afa87c to 00bfa90b has its CatchHandler @ 00afd64c */
LAB_00afa8e4:
  do {
    bVar4 = bVar5;
    lVar8 = (ulong)uVar7 * 0x1c + 0x10;
    uVar11 = (ulong)uVar7 - 1;
    do {
      uVar1 = uVar11 + 1;
      if (*(int *)(this + 0x80) - 1 <= uVar1) {
        uVar7 = 0;
        bVar5 = true;
        if (bVar4) {
          return;
        }
        goto LAB_00afa8e4;
      }
      lVar9 = *(long *)(this + 0x88);
      uVar10 = (ulong)((int)uVar11 + 2);
      pfVar3 = (float *)(lVar9 + lVar8);
      lVar8 = lVar8 + 0x1c;
                    /* try { // try from 00afa924 to 00bfa937 has its CatchHandler @ 00afea74 */
      uVar11 = uVar1;
    } while (*pfVar3 <= *(float *)(lVar9 + uVar10 * 0x1c + 0x10));
    puVar6 = (undefined8 *)(lVar9 + uVar1 * 0x1c);
    uVar14 = *(undefined8 *)((long)puVar6 + 0x14);
    lVar8 = uVar10 * 0x1c;
    puVar2 = (undefined8 *)(lVar9 + lVar8);
    uVar7 = (int)uVar1 + 1;
    uStack_30 = (undefined4)((ulong)*(undefined8 *)((long)puVar6 + 0xc) >> 0x20);
    uVar15 = puVar6[1];
    uVar12 = *puVar6;
    local_34 = (undefined4)((ulong)uVar15 >> 0x20);
    uVar13 = *(undefined8 *)((long)puVar2 + 0xc);
    *(undefined8 *)((long)puVar6 + 0x14) = *(undefined8 *)((long)puVar2 + 0x14);
    *(undefined8 *)((long)puVar6 + 0xc) = uVar13;
    uVar13 = *puVar2;
    puVar6[1] = puVar2[1];
    *puVar6 = uVar13;
    puVar2 = (undefined8 *)(*(long *)(this + 0x88) + lVar8);
    *(undefined8 *)((long)puVar2 + 0x14) = uVar14;
    *(ulong *)((long)puVar2 + 0xc) = CONCAT44(uStack_30,local_34);
    puVar2[1] = uVar15;
    *puVar2 = uVar12;
    bVar5 = false;
  } while( true );
}

