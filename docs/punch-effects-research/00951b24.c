
/* WARNING: Removing unreachable block (ram,0x009558e4) */
/* WARNING: Removing unreachable block (ram,0x00955604) */
/* WARNING: Removing unreachable block (ram,0x00955624) */
/* WARNING: Removing unreachable block (ram,0x009559a4) */
/* WARNING: Removing unreachable block (ram,0x009558c4) */
/* WARNING: Removing unreachable block (ram,0x00955964) */
/* WARNING: Removing unreachable block (ram,0x00955924) */
/* WARNING: Removing unreachable block (ram,0x00955510) */
/* WARNING: Removing unreachable block (ram,0x00955904) */
/* WARNING: Removing unreachable block (ram,0x00955944) */
/* WARNING: Removing unreachable block (ram,0x00955984) */
/* WARNING: Removing unreachable block (ram,0x00955484) */
/* WARNING: Removing unreachable block (ram,0x00955764) */
/* WARNING: Removing unreachable block (ram,0x009558a4) */
/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */
/* Particle::Init(eParticleType, float, float, float, float, float, int) */

void __thiscall
Particle::Init(float param_1,float param_2,float param_3,float param_4,float param_5,Particle *this,
              uint param_7,int param_8)

{
  char cVar1;
  long lVar2;
  undefined1 *puVar3;
  bool bVar4;
  int iVar5;
  int iVar6;
  int iVar7;
  int iVar8;
  WorldRenderer *pWVar9;
  undefined8 *puVar10;
  ItemInfoManager *this_00;
  undefined8 uVar11;
  long *plVar12;
  GameLogicComponent *pGVar13;
  NetObjectManager *pNVar14;
  long lVar15;
  uint uVar16;
  int *piVar17;
  float fVar18;
  undefined4 uVar19;
  undefined4 uVar20;
  float fVar21;
  float fVar22;
  float fVar23;
  long local_248;
  long local_240;
  long local_238;
  long local_230;
  long local_228;
  long local_220;
  long local_218;
  long local_210;
  long local_208;
  long local_200;
  long local_1f8;
  long local_1f0;
  float local_1e8;
  float fStack_1e4;
  float local_1e0;
  float fStack_1dc;
  float local_1d8;
  float fStack_1d4;
  float local_1d0;
  float fStack_1cc;
  float local_1c8 [5];
  undefined4 local_1b4;
  undefined4 local_1b0;
  undefined4 uStack_1ac;
  undefined1 auStack_1a8 [8];
  long local_1a0;
  float local_198;
  float fStack_194;
  undefined1 auStack_190 [8];
  long local_188;
  float local_180;
  float fStack_17c;
  undefined1 auStack_178 [8];
  long local_170;
  float local_168;
  float fStack_164;
  undefined1 auStack_160 [8];
  long local_158;
  float local_150;
  float local_14c;
  undefined1 auStack_148 [8];
  long local_140;
  float local_138;
  float local_134;
  undefined1 auStack_130 [8];
  long local_128;
  float local_120;
  float local_11c;
  undefined1 auStack_118 [8];
  long local_110;
  float local_108;
  float fStack_104;
  undefined1 auStack_100 [8];
  long local_f8;
  float local_f0;
  float fStack_ec;
  undefined1 auStack_e8 [8];
  long local_e0;
  float local_d8;
  float fStack_d4;
  undefined1 auStack_d0 [8];
  long local_c8;
  float local_c0;
  float fStack_bc;
  undefined1 auStack_b8 [8];
  long local_b0;
  float local_a8;
  float fStack_a4;
  undefined1 *local_a0;
  float local_94 [3];
  long local_88;

  lVar2 = ___stack_chk_guard;
  local_88 = ___stack_chk_guard;
  local_a0 = &DAT_016128e8;
  this[0x3c] = (Particle)0x64;
  *(uint *)(this + 8) = param_7;
  *(float *)(this + 0xc) = param_1;
  *(float *)(this + 0x10) = param_2;
  *(float *)(this + 0x1c) = param_3;
  *(float *)(this + 0x20) = param_4;
  *(undefined4 *)(this + 0x34) = 0;
  *(int *)(this + 0x38) = param_8;
  *(undefined8 *)(this + 0x14) = 0;
  uVar19 = 0;
  puVar3 = &DAT_016128e8;
  switch(param_7) {
  case 1:
  case 0x111:
    local_a0 = &DAT_016128e8;
    uVar19 = RandomRangeFloat(0.0,360.0);
    *(undefined4 *)(this + 0x1c) = uVar19;
    *(undefined4 *)(this + 0x34) = 0;
    goto LAB_00954800;
  case 2:
    local_a0 = &DAT_016128e8;
    uVar19 = RandomRangeFloat(0.0,360.0);
    *(undefined4 *)(this + 0x1c) = uVar19;
    *(undefined8 *)(this + 0x24) = 0x3f0000003dcccccd;
    break;
  case 3:
    *(undefined4 *)(this + 0x28) = 0x40f00000;
    *(undefined8 *)(this + 0x1c) = 0x3f40000000000000;
    if (param_4 == 1.0) {
      *(undefined4 *)(this + 0x28) = 0x40000000;
      *(undefined4 *)(this + 0x20) = 0x3e4ccccd;
    }
    *(undefined8 *)(this + 0x14) = 0xc1a0000000000000;
    *(undefined4 *)(this + 0x24) = 0;
    break;
  case 4:
    *(undefined4 *)(this + 0x28) = 0x3f800000;
    *(undefined8 *)(this + 0x1c) = 0x3f80000000000000;
    *(undefined8 *)(this + 0x14) = 0x4040000000000000;
    break;
  case 5:
    *(undefined4 *)(this + 0x28) = 0x40400000;
    local_a0 = &DAT_016128e8;
    uVar19 = RandomRangeFloat(0.8,1.0);
    *(undefined4 *)(this + 0x20) = uVar19;
    uVar19 = RandomRangeFloat(-10.0,10.0);
    *(undefined4 *)(this + 0x1c) = uVar19;
    uVar19 = RandomRangeFloat(-60.0,60.0);
    *(undefined4 *)(this + 0x24) = uVar19;
    if (param_3 == 0.0) {
      uVar19 = RandomRangeFloat(6.0,16.0);
    }
    else {
      uVar19 = RandomRangeFloat(-16.0,-6.0);
    }
    *(undefined4 *)(this + 0x14) = uVar19;
    uVar19 = RandomRangeFloat(-25.0,-15.0);
    *(undefined4 *)(this + 0x18) = uVar19;
    break;
  case 6:
    *(undefined8 *)(this + 0x24) = 0x3e99999a3dcccccd;
    *(undefined8 *)(this + 0x1c) = 0x3f80000000000000;
    break;
  case 7:
    *(undefined4 *)(this + 0x28) = 0x40000000;
    local_a0 = &DAT_016128e8;
    uVar19 = RandomRangeFloat(0.0,360.0);
    *(undefined4 *)(this + 0x1c) = uVar19;
    uVar19 = RandomRangeFloat(-720.0,720.0);
    *(undefined4 *)(this + 0x20) = uVar19;
    uVar19 = RandomRangeFloat(0.5,2.0);
    *(undefined4 *)(this + 0x24) = uVar19;
    fVar21 = (*(float *)(this + 0x1c) * 3.14159) / 180.0;
    fVar18 = cosf(fVar21);
    *(float *)(this + 0x14) = fVar18 * 60.0;
    fVar21 = sinf(fVar21);
    *(float *)(this + 0x18) = fVar21 * 60.0;
    *(float *)(this + 0xc) = (fVar18 * 60.0) / 6.0 + *(float *)(this + 0xc);
    *(float *)(this + 0x10) = (fVar21 * 60.0) / 6.0 + *(float *)(this + 0x10);
    break;
  case 8:
  case 0x21:
    uVar19 = *(undefined4 *)(&DAT_0111ed00 + (ulong)(param_4 == 1.0) * 4);
    *(undefined4 *)(this + 0x1c) = 0;
    *(undefined4 *)(this + 0x28) = 0x40200000;
    *(undefined4 *)(this + 0x20) = uVar19;
    *(float *)(this + 0x24) = param_1;
    local_a0 = &DAT_016128e8;
    uVar19 = RandomRangeFloat(-10.0,10.0);
    *(undefined4 *)(this + 0x14) = uVar19;
    *(undefined4 *)(this + 0x18) = 0;
    break;
  case 9:
    local_a0 = &DAT_016128e8;
    param_3 = (float)RandomRangeFloat(0.0,360.0);
    *(undefined4 *)(this + 0x28) = 0x3f000000;
    *(float *)(this + 0x1c) = param_3;
    *(undefined4 *)(this + 0x20) = 0x3dcccccd;
    *(undefined4 *)(this + 0x24) = 0x3f800000;
    param_3 = param_3 * 3.14159;
    goto LAB_009548f0;
  case 10:
  case 0x34:
  case 0x3d:
  case 0x3f:
  case 0x67:
  case 0x6d:
  case 0x6e:
  case 0x81:
  case 0x83:
  case 0x8b:
  case 0xf6:
  case 0xf8:
  case 0xfb:
  case 0x11b:
  case 0x12a:
  case 0x12f:
  case 0x132:
    *(undefined4 *)(this + 0x28) = 0x3e4ccccd;
    *(float *)(this + 0x20) = param_4 * 0.03125;
    *(undefined4 *)(this + 0x24) = 0x3f800000;
    break;
  case 0xb:
  case 0x8c:
  case 0xf9:
  case 0xfc:
  case 0x11c:
  case 0x133:
    local_a0 = &DAT_016128e8;
    uVar19 = RandomRangeFloat(0.0,360.0);
    *(undefined4 *)(this + 0x1c) = uVar19;
    *(undefined4 *)(this + 0x28) = 0x3e99999a;
    break;
  case 0xc:
  case 0x3c:
    *(undefined4 *)(this + 0x28) = 0x3e800000;
    fVar21 = (param_3 * 3.14159) / 180.0;
    local_a0 = &DAT_016128e8;
    fVar18 = cosf(fVar21);
    *(float *)(this + 0x14) = param_4 * 4.0 * fVar18;
    fVar18 = sinf(fVar21);
    fVar18 = fVar18 * param_4 * 4.0;
    uVar11 = 0x3f80000000000000;
    goto LAB_00954c44;
  case 0xd:
    *(float *)(this + 0x2c) = param_1;
    *(float *)(this + 0x30) = param_2;
    *(undefined4 *)(this + 0x28) = 0x40000000;
    local_a0 = &DAT_016128e8;
    uVar19 = RandomRangeFloat(0.0,360.0);
    *(undefined4 *)(this + 0x1c) = uVar19;
    *(undefined8 *)(this + 0x14) = 0;
    *(float *)(this + 0x24) = param_4;
    *(undefined4 *)(this + 0x20) = 0;
    break;
  case 0xe:
  case 0x11:
  case 0xdc:
  case 0x10f:
                    /* try { // try from 00951ec0 to 00a51ecb has its CatchHandler @ 00952278 */
    *(undefined4 *)(this + 0x20) = 0x3dcccccd;
    *(undefined4 *)(this + 0x24) = 0x3ecccccd;
    *(undefined4 *)(this + 0x18) = 0xc1f00000;
    local_a0 = &DAT_016128e8;
    fVar18 = (float)RandomRangeFloat(0.0,1.0);
    *(float *)(this + 0x28) = fVar18 + 1.5;
    break;
  case 0xf:
  case 0x89:
  case 0x90:
  case 0x9b:
  case 0x9c:
  case 0x9e:
  case 0xaa:
  case 0xae:
  case 0xbb:
  case 0xbc:
  case 0xbe:
  case 200:
  case 0xcb:
  case 0xcf:
  case 0xda:
  case 0xf1:
  case 0xfa:
  case 0x104:
  case 0x122:
  case 299:
  case 0x130:
    goto switchD_00951bd8_caseD_f;
  case 0x10:
  case 0x109:
    uVar19 = 0x3dcccccd;
    goto LAB_00953d04;
  case 0x12:
  case 0x66:
  case 0x6b:
    local_a0 = &DAT_016128e8;
    uVar19 = RandomRangeFloat(0.0,360.0);
    *(undefined4 *)(this + 0x1c) = uVar19;
    *(undefined4 *)(this + 0x28) = 0x40000000;
    *(undefined4 *)(this + 0x20) = 0x3f800000;
    *(int *)(this + 0x34) = (int)param_4;
    if ((int)param_4 == 0) {
      uVar19 = RandomRangeFloat(-10.0,10.0);
      *(undefined4 *)(this + 0x14) = uVar19;
      uVar19 = RandomRangeFloat(-10.0,10.0);
      *(undefined4 *)(this + 0x18) = uVar19;
                    /* catch() { ... } // from try @ 00952308 with catch @ 0095238c */
    }
    break;
  case 0x13:
    *(float *)(this + 0x24) = param_4;
    *(undefined4 *)(this + 0x28) = 0x3f000000;
    *(undefined4 *)(this + 0x20) = 0x3f800000;
    *(undefined8 *)(this + 0x14) = 0;
    break;
  case 0x14:
    *(undefined4 *)(this + 0x28) = 0x3f800000;
    *(int *)(this + 0x34) = (int)(param_4 * 1000.0);
    local_a0 = &DAT_016128e8;
    uVar19 = RandomRangeFloat(0.0,360.0);
    *(undefined4 *)(this + 0x1c) = uVar19;
    param_3 = (param_3 * 3.1415927) / 180.0;
    *(undefined4 *)(this + 0x20) = 0;
    *(undefined4 *)(this + 0x24) = 0x3dcccccd;
    fVar18 = cosf(param_3);
    fVar21 = 20.0;
    goto LAB_00954cd0;
  case 0x15:
  case 0x85:
  case 0xc9:
    *(undefined4 *)(this + 0x28) = 0x3e800000;
                    /* try { // try from 0095216c to 00a52177 has its CatchHandler @ 00952284 */
    fVar21 = (param_3 * 3.14159) / 180.0;
    local_a0 = &DAT_016128e8;
    fVar18 = cosf(fVar21);
    *(float *)(this + 0x14) = param_4 * 4.0 * fVar18;
    fVar18 = sinf(fVar21);
    *(float *)(this + 0x18) = fVar18 * param_4 * 4.0;
    *(undefined4 *)(this + 0x24) = 0x3f800000;
                    /* try { // try from 009521a4 to 00a521d3 has its CatchHandler @ 009521d8 */
    uVar19 = RandomRangeFloat(0.0,0.1);
    *(undefined4 *)(this + 0x20) = uVar19;
    break;
  case 0x16:
    *(undefined4 *)(this + 0x28) = 0x40400000;
    local_a0 = &DAT_016128e8;
    iVar5 = Random(2);
    if (iVar5 == 1) {
      *(undefined4 *)(this + 8) = 0x17;
    }
    uVar19 = RandomRangeFloat(0.8,1.0);
    *(undefined4 *)(this + 0x20) = uVar19;
    uVar19 = RandomRangeFloat(-10.0,10.0);
    *(undefined4 *)(this + 0x1c) = uVar19;
    uVar19 = RandomRangeFloat(-60.0,60.0);
    *(undefined4 *)(this + 0x24) = uVar19;
    uVar19 = RandomRangeFloat(-16.0,16.0);
    *(undefined4 *)(this + 0x14) = uVar19;
    uVar19 = RandomRangeFloat(-25.0,-15.0);
    *(undefined4 *)(this + 0x18) = uVar19;
    break;
  case 0x18:
    if (param_4 == 0.0) {
      local_a0 = &DAT_016128e8;
      uVar19 = RandomRangeFloat(0.0,360.0);
    }
    else {
      local_a0 = &DAT_016128e8;
      uVar19 = RandomRangeFloat(180.0,360.0);
    }
    *(undefined4 *)(this + 0x1c) = uVar19;
    *(undefined4 *)(this + 0x28) = 0x40000000;
    uVar19 = RandomRangeFloat(-720.0,720.0);
    *(undefined4 *)(this + 0x20) = uVar19;
    *(undefined4 *)(this + 0x24) = 0x3f800000;
    fVar18 = (float)RandomRangeFloat(40.0,160.0);
    fVar22 = (*(float *)(this + 0x1c) * 3.14159) / 180.0;
    local_94[0] = fVar18;
    fVar21 = cosf(fVar22);
    *(float *)(this + 0x14) = fVar18 * fVar21;
    fVar21 = sinf(fVar22);
    *(float *)(this + 0x18) = fVar21 * fVar18;
    uVar19 = RandomRange(0,4);
    *(undefined4 *)(this + 0x34) = uVar19;
    break;
  case 0x19:
    uVar11 = 0x4220000000000000;
    goto LAB_00954d8c;
  case 0x1a:
    uVar11 = 0x41a0000000000000;
LAB_00954d8c:
    *(undefined4 *)(this + 0x28) = 0x3f000000;
    *(undefined4 *)(this + 0x20) = 0x3f800000;
    *(undefined4 *)(this + 0x24) = 0x3f800000;
    *(undefined8 *)(this + 0x14) = uVar11;
    break;
  case 0x1b:
    *(undefined4 *)(this + 0x28) = 0x40000000;
    local_a0 = &DAT_016128e8;
    uVar19 = RandomRangeFloat(-1.0,1.0);
    *(undefined4 *)(this + 0x20) = uVar19;
    *(undefined4 *)(this + 0x24) = 0x3f000000;
    fVar21 = (param_3 * 3.1415927) / 180.0;
    fVar18 = cosf(fVar21);
    *(float *)(this + 0x14) = fVar18 * param_4;
    fVar18 = sinf(fVar21);
    *(undefined4 *)(this + 0x1c) = 0;
    *(float *)(this + 0x18) = fVar18 * param_4 + -150.0;
    break;
  case 0x1c:
  case 0x74:
    *(undefined4 *)(this + 0x28) = 0x40000000;
    *(undefined4 *)(this + 0x18) = 0x41200000;
    *(float *)(this + 0x14) = param_1;
    local_a0 = &DAT_016128e8;
    uVar19 = RandomRangeFloat(0.0,360.0);
    *(undefined4 *)(this + 0x1c) = uVar19;
    *(undefined8 *)(this + 0x20) = 0x3f80000042700000;
    break;
  case 0x1e:
  case 0x108:
                    /* try { // try from 009525bc to 00a525c3 has its CatchHandler @ 009526bc */
                    /* try { // try from 009525c4 to 00a525df has its CatchHandler @ 009523f4 */
    fVar21 = (param_3 * 3.14159) / 180.0;
    local_a0 = &DAT_016128e8;
    fVar18 = cosf(fVar21);
                    /* try { // try from 009525e0 to 00a5262f has its CatchHandler @ 009526bc */
    *(float *)(this + 0x14) = param_4 * 4.0 * fVar18;
    fVar18 = sinf(fVar21);
    *(undefined4 *)(this + 0x34) = 0;
    *(float *)(this + 0x18) = fVar18 * param_4 * 4.0;
    *(undefined8 *)(this + 0x24) = 0x3f0000003f800000;
    break;
  case 0x1f:
    *(undefined4 *)(this + 0x28) = 0x40000000;
    *(undefined4 *)(this + 0x18) = 0xc1200000;
    local_a0 = &DAT_016128e8;
    uVar19 = RandomRangeFloat(-2.0,2.0);
    *(undefined4 *)(this + 0x14) = uVar19;
    *(undefined8 *)(this + 0x20) = 0x3f80000000000000;
    break;
  case 0x20:
  case 0x62:
    *(undefined4 *)(this + 0x28) = 0x3f800000;
    local_a0 = &DAT_016128e8;
    uVar19 = RandomRangeFloat((float)0x3f666666,1.5);
    *(undefined4 *)(this + 0x20) = uVar19;
    uVar19 = RandomRangeFloat(0.3,0.6);
    *(undefined4 *)(this + 0x24) = uVar19;
    *(undefined8 *)(this + 0x14) = 0xc1a0000000000000;
    iVar5 = Random(2);
    if (iVar5 != 0) {
      *(undefined4 *)(this + 0x1c) = 0;
      break;
    }
    goto LAB_00954130;
  case 0x23:
  case 0xa7:
  case 0xe9:
  case 0x118:
  case 0x125:
  case 0x127:
    *(float *)(this + 0x24) = param_4;
    fVar21 = (param_3 * 3.1415927) / 180.0;
    *(undefined4 *)(this + 0x28) = 0x3f800000;
    local_a0 = &DAT_016128e8;
    fVar18 = cosf(fVar21);
    *(float *)(this + 0x14) = fVar18 * 60.0;
    fVar21 = sinf(fVar21);
    *(float *)(this + 0x18) = fVar21 * 60.0;
    if (param_4 == 1.0) {
      *(float *)(this + 0x14) = fVar18 * 60.0 * 4.0;
      *(float *)(this + 0x18) = fVar21 * 60.0 * 4.0;
    }
    break;
  case 0x25:
  case 0x26:
  case 0x27:
  case 0x28:
                    /* try { // try from 00951ef8 to 00a51f27 has its CatchHandler @ 00952270 */
    *(undefined4 *)(this + 0x28) = 0x41200000;
    fVar21 = (param_3 * 3.1415927) / 180.0;
    local_a0 = &DAT_016128e8;
    fVar18 = cosf(fVar21);
    *(float *)(this + 0x14) = fVar18 * param_4;
    fVar18 = sinf(fVar21);
                    /* try { // try from 00951f28 to 00a51f53 has its CatchHandler @ 00951e00 */
    *(float *)(this + 0x18) = fVar18 * param_4;
    *(undefined4 *)(this + 0x20) = 0x3e800000;
    *(undefined4 *)(this + 0x24) = 0x3f800000;
    *(uint *)(this + 0x34) = param_7 - 0x25;
    *(undefined4 *)(this + 8) = 0x25;
    pGVar13 = (GameLogicComponent *)GetGameLogic();
                    /* try { // try from 00951f54 to 00a51f6b has its CatchHandler @ 009521dc */
    local_150 = param_1;
    local_14c = param_2;
    FUN_010edbf8(&local_158,"audio/launch.wav",auStack_160);
    GameLogicComponent::PlayPositioned(pGVar13,&local_150,&local_158);
    puVar10 = (undefined8 *)(local_158 + -0x18);
    if (puVar10 == &DAT_016128d0) break;
    piVar17 = (int *)(local_158 + -8);
    do {
                    /* try { // try from 00951f94 to 00a51f9f has its CatchHandler @ 0095227c */
      iVar5 = *piVar17;
      cVar1 = '\x01';
      bVar4 = (bool)ExclusiveMonitorPass(piVar17,0x10);
      if (bVar4) {
        *piVar17 = iVar5 + -1;
        cVar1 = ExclusiveMonitorsStatus();
      }
    } while (cVar1 != '\0');
    goto LAB_00955490;
  case 0x29:
    *(undefined4 *)(this + 0x28) = 0x40000000;
    if (0.0 <= param_4) {
      *(int *)(this + 0x34) = (int)param_4;
      local_a0 = &DAT_016128e8;
      fVar18 = (float)RandomRangeFloat(170.0,220.0);
    }
    else {
      *(int *)(this + 0x34) = (int)-param_4;
      local_a0 = &DAT_016128e8;
      fVar18 = (float)RandomRangeFloat(40.0,170.0);
    }
    fVar22 = (param_3 * 3.1415927) / 180.0;
    local_94[0] = fVar18;
    fVar21 = cosf(fVar22);
    *(float *)(this + 0x14) = fVar18 * fVar21;
    fVar21 = sinf(fVar22);
    *(float *)(this + 0x18) = fVar21 * fVar18;
    uVar19 = RandomRangeFloat(0.7,1.2);
    *(undefined4 *)(this + 0x20) = uVar19;
    *(undefined4 *)(this + 0x24) = 0x3f800000;
    break;
  case 0x2a:
  case 0x2d:
  case 0xc3:
  case 0xe1:
    this[0x3c] = (Particle)0x0;
    local_a0 = &DAT_016128e8;
    pGVar13 = (GameLogicComponent *)GetGameLogic();
                    /* try { // try from 00951ffc to 00a5216b has its CatchHandler @ 00951e00 */
    local_138 = param_1;
    local_134 = param_2;
    FUN_010edbf8(&local_140,"audio/splat.wav",auStack_148);
    GameLogicComponent::PlayPositioned(pGVar13,&local_138,&local_140);
    if ((undefined8 *)(local_140 + -0x18) != &DAT_016128d0) {
      piVar17 = (int *)(local_140 + -8);
      do {
        iVar5 = *piVar17;
        cVar1 = '\x01';
        bVar4 = (bool)ExclusiveMonitorPass(piVar17,0x10);
        if (bVar4) {
          *piVar17 = iVar5 + -1;
          cVar1 = ExclusiveMonitorsStatus();
        }
      } while (cVar1 != '\0');
      if (iVar5 < 1) {
        operator_delete((undefined8 *)(local_140 + -0x18));
      }
    }
    uVar20 = RandomRangeFloat(20.0,30.0);
    uVar19 = 0x40c00000;
    if (param_7 != 0xc3) {
      uVar19 = uVar20;
    }
    *(undefined4 *)(this + 0x28) = uVar19;
    uVar19 = RandomRangeFloat(0.5,1.2);
    *(undefined4 *)(this + 0x20) = uVar19;
    *(undefined4 *)(this + 0x24) = 0x3f800000;
    uVar19 = RandomRangeFloat(0.0,360.0);
    *(undefined4 *)(this + 0x1c) = uVar19;
    break;
  case 0x2b:
  case 0x37:
  case 0x47:
  case 0x5e:
  case 0xed:
  case 0xf2:
  case 0x103:
  case 0x113:
    goto switchD_00951bd8_caseD_2b;
  case 0x2f:
    local_a0 = &DAT_016128e8;
    uVar19 = RandomRange(0,2);
    *(undefined4 *)(this + 0x34) = uVar19;
    fVar18 = (float)RandomRangeFloat(50.0,100.0);
    fVar21 = (float)RandomRangeFloat(0.0,360.0);
    fVar23 = (fVar21 * 3.1415927) / 180.0;
    fVar22 = cosf(fVar23);
    *(float *)(this + 0x14) = fVar18 * fVar22;
    fVar22 = sinf(fVar23);
    *(float *)(this + 0x20) = fVar18;
    *(float *)(this + 0x24) = fVar21;
    *(float *)(this + 0x18) = fVar18 * fVar22;
    *(undefined4 *)(this + 0x28) = 0x40800000;
    break;
  case 0x31:
  case 0x106:
    local_a0 = &DAT_016128e8;
    uVar20 = RandomRangeFloat(-10.0,0.0);
    uVar19 = 0;
    if (param_4 != 1.0) {
      uVar19 = uVar20;
    }
    *(undefined4 *)(this + 0x20) = uVar19;
    *(undefined8 *)(this + 0x24) = 0x4120000000000000;
    iVar5 = RandomRange(0,2);
    *(float *)(this + 0x1c) = (float)iVar5 * 180.0;
    uVar19 = RandomRangeFloat(-8.0,8.0);
    *(undefined4 *)(this + 0x14) = uVar19;
    uVar19 = RandomRangeFloat(-30.0,30.0);
    *(undefined4 *)(this + 0x18) = uVar19;
    break;
  case 0x32:
    local_a0 = &DAT_016128e8;
    uVar19 = RandomRangeFloat(-10.0,10.0);
    *(undefined4 *)(this + 0x18) = uVar19;
    if ((param_3 <= 90.0) || (270.0 <= param_3)) {
      fVar18 = (float)RandomRangeFloat(5.0,25.0);
    }
    else {
      fVar18 = (float)RandomRangeFloat(5.0,25.0);
      fVar18 = -fVar18;
    }
    *(float *)(this + 0x14) = fVar18;
    uVar19 = RandomRangeFloat(5.0,10.0);
    *(undefined4 *)(this + 0x28) = uVar19;
    *(undefined4 *)(this + 0x20) = 0x3dcccccd;
    break;
  case 0x33:
    local_a0 = &DAT_016128e8;
    uVar19 = RandomRangeFloat(0.0,1.0);
    *(undefined4 *)(this + 0x20) = uVar19;
    uVar19 = RandomRangeFloat(0.8,1.5);
    *(undefined4 *)(this + 0x24) = uVar19;
    if (360.0 <= param_3) {
      param_3 = param_3 + -360.0;
    }
    fVar21 = (param_3 * 3.1415927) / 180.0;
    fVar18 = cosf(fVar21);
    *(float *)(this + 0x14) = fVar18 * 120.0;
    fVar18 = sinf(fVar21);
    *(float *)(this + 0x18) = fVar18 * 120.0;
    *(undefined4 *)(this + 0x28) = 0x40a00000;
    *(int *)(this + 0x34) = (int)param_4;
    fVar21 = (float)RandomRangeFloat(-30.0,30.0);
    fVar21 = param_3 + 90.0 + fVar21;
    fVar18 = fVar21 + 360.0;
    if (0.0 <= fVar21) {
      fVar18 = fVar21;
    }
    *(float *)(this + 0x1c) = fVar18;
    if (360.0 <= fVar18) {
      *(float *)(this + 0x1c) = fVar18 + -360.0;
    }
    break;
  case 0x35:
  case 0x3e:
    local_a0 = &DAT_016128e8;
    uVar19 = RandomRangeFloat(0.0,360.0);
    *(undefined4 *)(this + 0x1c) = uVar19;
    *(undefined4 *)(this + 0x28) = 0x3f000000;
    *(undefined4 *)(this + 0x20) = 0x3f800000;
    fVar21 = (float)RandomRangeFloat(0.4,1.0);
    fVar18 = fVar21 + param_4;
    if (param_4 == 0.0) {
      fVar18 = fVar21;
    }
    *(float *)(this + 0x24) = fVar18;
    param_3 = param_3 * 3.1415927;
    goto LAB_009548f0;
  case 0x36:
    *(undefined4 *)(this + 0x20) = 0x3c23d70a;
    local_a0 = &DAT_016128e8;
    uVar19 = RandomRangeFloat(0.0,1.0);
    *(undefined4 *)(this + 0x24) = uVar19;
    uVar19 = RandomRangeFloat(0.0,360.0);
    *(undefined4 *)(this + 0x1c) = uVar19;
    *(undefined4 *)(this + 0x28) = 0x40a00000;
    break;
  case 0x38:
    *(undefined4 *)(this + 0x20) = 0x3dcccccd;
    local_a0 = &DAT_016128e8;
    uVar19 = RandomRangeFloat(-360.0,360.0);
    *(undefined4 *)(this + 0x24) = uVar19;
    uVar19 = RandomRangeFloat(0.0,360.0);
    *(undefined4 *)(this + 0x1c) = uVar19;
    uVar19 = Random(4);
    *(undefined4 *)(this + 0x34) = uVar19;
    fVar18 = (float)RandomRangeFloat(0.25,1.0);
    *(float *)(this + 0x28) = fVar18 + 1.0;
    break;
  case 0x39:
  case 0x44:
  case 0x8e:
  case 0x12d:
    local_a0 = &DAT_016128e8;
    uVar19 = RandomRangeFloat(0.0,360.0);
    puVar3 = local_a0;
switchD_00951bd8_caseD_2b:
    local_a0 = puVar3;
    *(undefined4 *)(this + 0x1c) = uVar19;
    puVar3 = local_a0;
    if (param_7 == 0x113) {
      *(int *)(this + 0x34) = (int)param_5;
    }
    else if (param_7 == 0x44) {
                    /* try { // try from 00951fcc to 00a51ffb has its CatchHandler @ 00952274 */
      uVar19 = RandomRange(0,4);
      *(undefined4 *)(this + 0x34) = uVar19;
      puVar3 = local_a0;
    }
switchD_00951bd8_caseD_f3:
    local_a0 = puVar3;
    *(undefined8 *)(this + 0x20) = 0x3f8000003dcccccd;
    *(undefined4 *)(this + 0x28) = 0x3ecccccd;
    fVar21 = (float)RandomRangeFloat(-5.0,5.0);
    fVar21 = fVar21 + param_3;
    fVar18 = fVar21 + 360.0;
    if (0.0 <= fVar21) {
      fVar18 = fVar21;
    }
    if (360.0 <= fVar18) {
      fVar18 = fVar18 + -360.0;
    }
    if (param_7 == 0x47) {
      *(undefined4 *)(this + 0x20) = 0x3f800000;
      *(float *)(this + 0x1c) = fVar18;
    }
    if (param_4 == -1.0) break;
    fVar21 = (float)RandomRangeFloat(-20.0,20.0);
    fVar22 = (fVar18 * 3.1415927) / 180.0;
    fVar18 = cosf(fVar22);
    *(float *)(this + 0x14) = fVar21 + (param_4 / 0.2) * fVar18;
    fVar18 = (float)RandomRangeFloat(-20.0,20.0);
                    /* catch() { ... } // from try @ 00951e80 with catch @ 00952148 */
    goto LAB_00953138;
  case 0x3a:
    *(undefined8 *)(this + 0x24) = 0x3f8000003f800000;
    *(undefined8 *)(this + 0x1c) = 0x4020000000000000;
    local_a0 = &DAT_016128e8;
    fVar18 = (float)RandomRangeFloat(-5.0,5.0);
    fVar18 = fVar18 + param_3;
    param_3 = fVar18 + 360.0;
    if (0.0 <= fVar18) {
      param_3 = fVar18;
    }
    if (360.0 <= param_3) {
      param_3 = param_3 + -360.0;
    }
    param_3 = param_3 * 3.1415927;
    goto LAB_00955234;
  case 0x3b:
    *(undefined4 *)(this + 0x28) = 0x40000000;
    *(undefined8 *)(this + 0x20) = 0x3f8000003f000000;
    local_a0 = &DAT_016128e8;
    uVar19 = RandomRangeFloat(-10.0,10.0);
    *(undefined4 *)(this + 0x14) = uVar19;
    uVar19 = RandomRangeFloat(10.0,20.0);
    *(undefined4 *)(this + 0x18) = uVar19;
    break;
  case 0x40:
  case 0x79:
  case 0x7a:
  case 0x7b:
  case 0x10a:
    *(undefined4 *)(this + 0x28) = 0x3e800000;
    fVar21 = (param_3 * 3.14159) / 180.0;
    local_a0 = &DAT_016128e8;
    fVar18 = cosf(fVar21);
    *(float *)(this + 0x14) = param_4 * 4.0 * fVar18;
                    /* try { // try from 00951e80 to 00a51e97 has its CatchHandler @ 00952148 */
    fVar18 = sinf(fVar21);
    *(float *)(this + 0x18) = fVar18 * param_4 * 4.0;
    *(undefined8 *)(this + 0x20) = 0x3f80000000000000;
    uVar19 = RandomRangeFloat(0.0,360.0);
    *(undefined4 *)(this + 0x1c) = uVar19;
    break;
  case 0x41:
    *(undefined4 *)(this + 0x20) = 0x3f800000;
    local_a0 = &DAT_016128e8;
    uVar19 = RandomRangeFloat(0.0,360.0);
    *(undefined4 *)(this + 0x1c) = uVar19;
    uVar19 = RandomRangeFloat(270.0,720.0);
    *(undefined4 *)(this + 0x24) = uVar19;
    uVar19 = RandomRangeFloat(-20.0,20.0);
    *(undefined4 *)(this + 0x14) = uVar19;
    uVar19 = RandomRangeFloat(-30.0,0.0);
    *(undefined4 *)(this + 0x18) = uVar19;
    if (*(float *)(this + 0x14) < 0.0) {
      *(float *)(this + 0x24) = -*(float *)(this + 0x24);
    }
    *(undefined4 *)(this + 0x28) = 0x3f800000;
    break;
  case 0x45:
    *(undefined8 *)(this + 0x14) = 0;
    *(undefined4 *)(this + 0x1c) = 0;
    *(undefined4 *)(this + 0x24) = 0x3f800000;
    *(undefined4 *)(this + 0x28) = 0x3f800000;
    if (param_3 != 1.0) break;
    local_a0 = &DAT_016128e8;
    pGVar13 = (GameLogicComponent *)GetGameLogic();
    local_108 = param_1;
    fStack_104 = param_2;
    FUN_010edbf8(&local_110,"audio/metal_destroy.wav",auStack_118);
    GameLogicComponent::PlayPositioned(pGVar13,&local_108,&local_110);
    puVar10 = (undefined8 *)(local_110 + -0x18);
    if (puVar10 == &DAT_016128d0) break;
    piVar17 = (int *)(local_110 + -8);
    do {
      iVar5 = *piVar17;
      cVar1 = '\x01';
      bVar4 = (bool)ExclusiveMonitorPass(piVar17,0x10);
      if (bVar4) {
        *piVar17 = iVar5 + -1;
        cVar1 = ExclusiveMonitorsStatus();
      }
    } while (cVar1 != '\0');
    goto LAB_00955490;
  case 0x46:
    *(undefined8 *)(this + 0x24) = 0x3f8000003f800000;
    local_a0 = &DAT_016128e8;
    uVar19 = Random(6);
    switch(uVar19) {
    case 0:
      uVar19 = 0xff96;
      break;
    case 1:
      *(undefined4 *)(this + 0x34) = 0xff0096;
      goto switchD_009547f0_default;
    case 2:
      uVar19 = 0xff000096;
      break;
    case 3:
      uVar19 = 0xffff96;
      break;
    case 4:
      uVar19 = 0xff00ff96;
      break;
    case 5:
      uVar19 = 0xffff0096;
      break;
    default:
      goto switchD_009547f0_default;
    }
    *(undefined4 *)(this + 0x34) = uVar19;
switchD_009547f0_default:
    uVar19 = RandomRangeFloat(-30.0,30.0);
    *(undefined4 *)(this + 0x14) = uVar19;
    uVar19 = RandomRangeFloat(-30.0,30.0);
    *(undefined4 *)(this + 0x18) = uVar19;
    break;
  case 0x48:
    *(undefined4 *)(this + 0x20) = 0;
    *(undefined4 *)(this + 0x24) = 0;
    *(int *)(this + 0x34) = (int)param_4;
    local_a0 = &DAT_016128e8;
    uVar19 = RandomRangeFloat(0.75,1.0);
    *(undefined4 *)(this + 0x28) = uVar19;
    break;
  case 0x49:
    *(undefined4 *)(this + 0x28) = 0x41200000;
    fVar21 = (param_3 * 3.1415927) / 180.0;
    local_a0 = &DAT_016128e8;
    fVar18 = cosf(fVar21);
    *(float *)(this + 0x14) = fVar18 * param_4;
    fVar18 = sinf(fVar21);
    *(float *)(this + 0x18) = fVar18 * param_4;
    *(undefined8 *)(this + 0x20) = 0x3f8000003e800000;
    pGVar13 = (GameLogicComponent *)GetGameLogic();
    local_168 = param_1;
    fStack_164 = param_2;
    FUN_010edbf8(&local_170,"audio/launch.wav",auStack_178);
    GameLogicComponent::PlayPositioned(pGVar13,&local_168,&local_170);
    puVar10 = (undefined8 *)(local_170 + -0x18);
    if (puVar10 == &DAT_016128d0) break;
    piVar17 = (int *)(local_170 + -8);
    do {
      iVar5 = *piVar17;
      cVar1 = '\x01';
      bVar4 = (bool)ExclusiveMonitorPass(piVar17,0x10);
      if (bVar4) {
        *piVar17 = iVar5 + -1;
        cVar1 = ExclusiveMonitorsStatus();
      }
    } while (cVar1 != '\0');
    goto LAB_00955490;
  case 0x4a:
  case 0x4b:
  case 0x4c:
  case 0xe0:
  case 0x107:
    *(undefined4 *)(this + 0x28) = 0x40000000;
    if (param_7 == 0x4c) {
      local_a0 = &DAT_016128e8;
      pWVar9 = (WorldRenderer *)GetWorldRenderer();
      iVar5 = WorldRenderer::PickNoteFromY(pWVar9,(int)(param_2 * 0.03125),(int)-param_4,true);
                    /* try { // try from 00951e00 to 00a51e7f has its CatchHandler @ 00951e00
                       catch() { ... } // from try @ 00951e00 with catch @ 00951e00
                       catch() { ... } // from try @ 00951f28 with catch @ 00951e00
                       catch() { ... } // from try @ 00951ffc with catch @ 00951e00
                       catch() { ... } // from try @ 00952268 with catch @ 00951e00 */
      toString<int>(iVar5);
      FUN_010eec14(&local_a0,&local_1f8);
      puVar10 = (undefined8 *)(local_1f8 + -0x18);
      if (puVar10 != &DAT_016128d0) {
        piVar17 = (int *)(local_1f8 + -8);
        do {
          iVar5 = *piVar17;
          cVar1 = '\x01';
          bVar4 = (bool)ExclusiveMonitorPass(piVar17,0x10);
          if (bVar4) {
            *piVar17 = iVar5 + -1;
            cVar1 = ExclusiveMonitorsStatus();
          }
        } while (cVar1 != '\0');
LAB_0095551c:
        if (iVar5 < 1) {
          operator_delete(puVar10);
        }
      }
    }
    else {
      local_a0 = &DAT_016128e8;
      pWVar9 = (WorldRenderer *)GetWorldRenderer();
      iVar5 = WorldRenderer::PickNoteFromY(pWVar9,(int)(param_2 * 0.03125),(int)-param_4,false);
      toString<int>(iVar5);
      FUN_010eec14(&local_a0,&local_1f0);
      puVar10 = (undefined8 *)(local_1f0 + -0x18);
      if (puVar10 != &DAT_016128d0) {
        piVar17 = (int *)(local_1f0 + -8);
        do {
          iVar5 = *piVar17;
          cVar1 = '\x01';
          bVar4 = (bool)ExclusiveMonitorPass(piVar17,0x10);
          if (bVar4) {
            *piVar17 = iVar5 + -1;
            cVar1 = ExclusiveMonitorsStatus();
          }
        } while (cVar1 != '\0');
        goto LAB_0095551c;
      }
    }
    if ((int)param_7 < 0xe0) {
      if (param_7 == 0x4a) {
        uVar11 = GetGameLogic();
        FUN_00835f14(&local_208,"audio/notes/piano_",&local_a0);
        plVar12 = (long *)FUN_010ee814(&local_208,".wav",4);
        local_200 = *plVar12;
        *plVar12 = (long)&DAT_016128e8;
        GameLogicComponent::PlaySoundAsMusic((GameLogicComponent *)0x3f800000,uVar11,&local_200);
        if ((undefined8 *)(local_200 + -0x18) != &DAT_016128d0) {
          piVar17 = (int *)(local_200 + -8);
          do {
            iVar5 = *piVar17;
            cVar1 = '\x01';
            bVar4 = (bool)ExclusiveMonitorPass(piVar17,0x10);
            if (bVar4) {
              *piVar17 = iVar5 + -1;
              cVar1 = ExclusiveMonitorsStatus();
            }
          } while (cVar1 != '\0');
          if (iVar5 < 1) {
            operator_delete((undefined8 *)(local_200 + -0x18));
          }
        }
        puVar10 = (undefined8 *)(local_208 + -0x18);
        if (puVar10 != &DAT_016128d0) {
          piVar17 = (int *)(local_208 + -8);
          do {
            iVar5 = *piVar17;
            cVar1 = '\x01';
            bVar4 = (bool)ExclusiveMonitorPass(piVar17,0x10);
            if (bVar4) {
              *piVar17 = iVar5 + -1;
              cVar1 = ExclusiveMonitorsStatus();
            }
          } while (cVar1 != '\0');
          goto LAB_009558b0;
        }
      }
      else if (param_7 == 0x4b) {
        uVar11 = GetGameLogic();
                    /* try { // try from 009523f4 to 00a525bb has its CatchHandler @ 009523f4
                       catch() { ... } // from try @ 009523f4 with catch @ 009523f4
                       catch() { ... } // from try @ 009525c4 with catch @ 009523f4
                       catch() { ... } // from try @ 00952630 with catch @ 009523f4
                       catch() { ... } // from try @ 00952684 with catch @ 009523f4 */
        FUN_00835f14(&local_218,"audio/notes/bass_",&local_a0);
        plVar12 = (long *)FUN_010ee814(&local_218,".wav",4);
        local_210 = *plVar12;
        *plVar12 = (long)&DAT_016128e8;
        GameLogicComponent::PlaySoundAsMusic((GameLogicComponent *)0x3f800000,uVar11,&local_210);
        if ((undefined8 *)(local_210 + -0x18) != &DAT_016128d0) {
          piVar17 = (int *)(local_210 + -8);
          do {
            iVar5 = *piVar17;
            cVar1 = '\x01';
            bVar4 = (bool)ExclusiveMonitorPass(piVar17,0x10);
            if (bVar4) {
              *piVar17 = iVar5 + -1;
              cVar1 = ExclusiveMonitorsStatus();
            }
          } while (cVar1 != '\0');
          if (iVar5 < 1) {
                    /* try { // try from 0095593c to 00a55a07 has its CatchHandler @ 00955a28 */
            operator_delete((undefined8 *)(local_210 + -0x18));
          }
        }
        puVar10 = (undefined8 *)(local_218 + -0x18);
        if (puVar10 != &DAT_016128d0) {
          piVar17 = (int *)(local_218 + -8);
          do {
            iVar5 = *piVar17;
            cVar1 = '\x01';
            bVar4 = (bool)ExclusiveMonitorPass(piVar17,0x10);
            if (bVar4) {
              *piVar17 = iVar5 + -1;
              cVar1 = ExclusiveMonitorsStatus();
            }
          } while (cVar1 != '\0');
LAB_009558b0:
          if (iVar5 < 1) {
            operator_delete(puVar10);
          }
        }
      }
      else {
LAB_00954e10:
        uVar11 = GetGameLogic();
        FUN_00835f14(&local_248,"audio/notes/drum_",&local_a0);
        plVar12 = (long *)FUN_010ee814(&local_248,".wav",4);
        local_240 = *plVar12;
        *plVar12 = (long)&DAT_016128e8;
        GameLogicComponent::PlaySoundAsMusic((GameLogicComponent *)0x3f800000,uVar11,&local_240);
        if ((undefined8 *)(local_240 + -0x18) != &DAT_016128d0) {
          piVar17 = (int *)(local_240 + -8);
          do {
            iVar5 = *piVar17;
            cVar1 = '\x01';
            bVar4 = (bool)ExclusiveMonitorPass(piVar17,0x10);
            if (bVar4) {
              *piVar17 = iVar5 + -1;
              cVar1 = ExclusiveMonitorsStatus();
            }
          } while (cVar1 != '\0');
          if (iVar5 < 1) {
            operator_delete((undefined8 *)(local_240 + -0x18));
          }
        }
        puVar10 = (undefined8 *)(local_248 + -0x18);
        if (puVar10 != &DAT_016128d0) {
          piVar17 = (int *)(local_248 + -8);
          do {
            iVar5 = *piVar17;
            cVar1 = '\x01';
            bVar4 = (bool)ExclusiveMonitorPass(piVar17,0x10);
            if (bVar4) {
              *piVar17 = iVar5 + -1;
              cVar1 = ExclusiveMonitorsStatus();
            }
          } while (cVar1 != '\0');
          goto LAB_009558b0;
        }
      }
    }
    else if (param_7 == 0xe0) {
      uVar11 = GetGameLogic();
      FUN_00835f14(&local_228,"audio/notes/sax_",&local_a0);
      plVar12 = (long *)FUN_010ee814(&local_228,".wav",4);
      local_220 = *plVar12;
      *plVar12 = (long)&DAT_016128e8;
      GameLogicComponent::PlaySoundAsMusic((GameLogicComponent *)0x3f800000,uVar11,&local_220);
      if ((undefined8 *)(local_220 + -0x18) != &DAT_016128d0) {
        piVar17 = (int *)(local_220 + -8);
        do {
          iVar5 = *piVar17;
          cVar1 = '\x01';
          bVar4 = (bool)ExclusiveMonitorPass(piVar17,0x10);
          if (bVar4) {
            *piVar17 = iVar5 + -1;
            cVar1 = ExclusiveMonitorsStatus();
          }
        } while (cVar1 != '\0');
        if (iVar5 < 1) {
          operator_delete((undefined8 *)(local_220 + -0x18));
        }
      }
      puVar10 = (undefined8 *)(local_228 + -0x18);
      if (puVar10 != &DAT_016128d0) {
        piVar17 = (int *)(local_228 + -8);
        do {
          iVar5 = *piVar17;
          cVar1 = '\x01';
          bVar4 = (bool)ExclusiveMonitorPass(piVar17,0x10);
          if (bVar4) {
            *piVar17 = iVar5 + -1;
            cVar1 = ExclusiveMonitorsStatus();
          }
        } while (cVar1 != '\0');
        goto LAB_009558b0;
      }
    }
    else {
      if (param_7 != 0x107) goto LAB_00954e10;
      uVar11 = GetGameLogic();
      FUN_00835f14(&local_238,"audio/notes/lyre_",&local_a0);
      plVar12 = (long *)FUN_010ee814(&local_238,".wav",4);
      local_230 = *plVar12;
      *plVar12 = (long)&DAT_016128e8;
      GameLogicComponent::PlaySoundAsMusic((GameLogicComponent *)0x3f800000,uVar11,&local_230);
      if ((undefined8 *)(local_230 + -0x18) != &DAT_016128d0) {
        piVar17 = (int *)(local_230 + -8);
        do {
          iVar5 = *piVar17;
          cVar1 = '\x01';
          bVar4 = (bool)ExclusiveMonitorPass(piVar17,0x10);
          if (bVar4) {
            *piVar17 = iVar5 + -1;
            cVar1 = ExclusiveMonitorsStatus();
          }
        } while (cVar1 != '\0');
        if (iVar5 < 1) {
          operator_delete((undefined8 *)(local_230 + -0x18));
        }
      }
      puVar10 = (undefined8 *)(local_238 + -0x18);
      if (puVar10 != &DAT_016128d0) {
        piVar17 = (int *)(local_238 + -8);
        do {
          iVar5 = *piVar17;
          cVar1 = '\x01';
          bVar4 = (bool)ExclusiveMonitorPass(piVar17,0x10);
          if (bVar4) {
            *piVar17 = iVar5 + -1;
            cVar1 = ExclusiveMonitorsStatus();
          }
        } while (cVar1 != '\0');
        goto LAB_009558b0;
      }
    }
    uVar19 = Random(2);
    *(undefined4 *)(this + 0x34) = uVar19;
    *(undefined4 *)(this + 0x20) = 0x40000000;
    uVar19 = RandomRangeFloat(-10.0,10.0);
    *(undefined4 *)(this + 0x1c) = uVar19;
    uVar19 = RandomRangeFloat(-60.0,60.0);
    *(undefined4 *)(this + 0x24) = uVar19;
    uVar19 = RandomRangeFloat(-16.0,16.0);
    *(undefined4 *)(this + 0x14) = uVar19;
    uVar19 = RandomRangeFloat(-25.0,-15.0);
    *(undefined4 *)(this + 0x18) = uVar19;
    break;
  case 0x4d:
    *(undefined4 *)(this + 0x28) = 0x3f000000;
    *(undefined8 *)(this + 0x20) = 0x3f8000003f800000;
    local_a0 = &DAT_016128e8;
    uVar19 = RandomRangeFloat(0.0,360.0);
    *(undefined4 *)(this + 0x1c) = uVar19;
    break;
  case 0x4e:
    local_a0 = &DAT_016128e8;
    uVar19 = RandomRangeFloat(0.0,360.0);
    *(undefined4 *)(this + 0x1c) = uVar19;
    uVar19 = RandomRangeFloat(-720.0,720.0);
    *(undefined4 *)(this + 0x24) = uVar19;
    *(undefined4 *)(this + 0x28) = 0x3f800000;
    uVar19 = RandomRangeFloat(0.25,0.75);
    *(undefined4 *)(this + 0x20) = uVar19;
    uVar19 = RandomRangeFloat(-10.0,10.0);
    *(undefined4 *)(this + 0x14) = uVar19;
    uVar19 = RandomRangeFloat(-10.0,10.0);
    *(undefined4 *)(this + 0x18) = uVar19;
    break;
  case 0x4f:
    *(undefined4 *)(this + 0x20) = 0x3f000000;
    *(undefined4 *)(this + 0x28) = 0x3f800000;
    *(undefined4 *)(this + 0x18) = 0x41a00000;
    break;
  case 0x50:
    local_a0 = &DAT_016128e8;
    uVar19 = RandomRangeFloat(0.0,360.0);
    *(undefined4 *)(this + 0x1c) = uVar19;
    *(undefined4 *)(this + 0x28) = 0x3f000000;
    *(undefined8 *)(this + 0x20) = 0x3e8000003f800000;
    if (param_4 == 0.0) {
      uVar19 = RandomRangeFloat(-30.0,30.0);
      *(undefined4 *)(this + 0x14) = uVar19;
      *(undefined4 *)(this + 0x18) = 0x42200000;
      break;
    }
    fVar18 = 3.1415927;
    goto LAB_00955230;
  case 0x51:
    local_a0 = &DAT_016128e8;
    uVar19 = RandomRangeFloat(0.0,360.0);
    *(undefined4 *)(this + 0x1c) = uVar19;
    *(undefined4 *)(this + 0x28) = 0x3f800000;
    param_3 = (param_3 * 3.1415927) / 180.0;
    fVar18 = cosf(param_3);
    fVar21 = 80.0;
    goto LAB_00954cd0;
  case 0x52:
  case 0x10c:
    local_1c8[4] = -param_3;
    local_1b0 = 0;
    uStack_1ac = 0;
    local_1b4 = 0x437a0000;
    local_a0 = &DAT_016128e8;
    fVar18 = (float)AngleBetweenPointsInDegrees(&local_1b0,local_1c8 + 4);
    *(float *)(this + 0x1c) = fVar18;
    fVar21 = (fVar18 * 3.1415927) / 180.0;
    fVar18 = cosf(fVar21);
    fVar21 = sinf(fVar21);
    param_4 = fVar21 * -250.0 + param_4;
    if (param_4 <= 0.0) {
      param_4 = 0.0;
    }
    *(undefined4 *)(this + 0x28) = 0x3f000000;
    *(float *)(this + 0x14) = fVar18 * -250.0 + param_3;
    *(float *)(this + 0x18) = param_4;
    *(undefined4 *)(this + 0x20) = 0x3f800000;
    break;
  case 0x53:
    *(undefined4 *)(this + 0x28) = 0x40000000;
    *(undefined8 *)(this + 0x20) = 0x3f8000003c23d70a;
    local_a0 = &DAT_016128e8;
    lVar15 = GetApp();
    iVar5 = *(int *)(lVar15 + 0x1128);
    *(undefined4 *)(this + 0x14) = 0;
    *(undefined4 *)(this + 0x18) = 0;
    if (iVar5 < 0x1c) {
      param_4 = (float)(int)param_4;
    }
    *(undefined4 *)(this + 0x34) = 0;
    *(float *)(this + 0x38) = param_4;
    break;
  case 0x54:
    *(float *)(this + 0x20) = param_3;
    *(undefined4 *)(this + 0x14) = 0;
    *(undefined4 *)(this + 0x18) = 0xc3480000;
    *(undefined4 *)(this + 0x28) = 0x3ecccccd;
    *(undefined4 *)(this + 0x2c) = 0x3c23d70a;
    *(undefined4 *)(this + 0x1c) = 0x43870000;
    *(float *)(this + 0x24) = param_4;
    break;
  case 0x55:
    local_a0 = &DAT_016128e8;
    uVar19 = RandomRangeFloat(0.0,360.0);
    *(undefined4 *)(this + 0x1c) = uVar19;
    *(undefined4 *)(this + 0x20) = 0x3f000000;
    *(undefined4 *)(this + 0x24) = 0x3f000000;
    *(undefined4 *)(this + 0x28) = 0x3f800000;
    *(undefined4 *)(this + 0x34) = 0;
    uVar19 = RandomRangeFloat(-10.0,10.0);
    *(undefined4 *)(this + 0x14) = uVar19;
    uVar19 = RandomRangeFloat(-10.0,10.0);
    *(undefined4 *)(this + 0x18) = uVar19;
    break;
  case 0x56:
    *(undefined4 *)(this + 0x20) = 0;
    *(undefined4 *)(this + 0x24) = 0;
    *(int *)(this + 0x34) = (int)param_4;
    local_a0 = &DAT_016128e8;
    uVar19 = RandomRangeFloat(0.25,0.5);
    *(undefined4 *)(this + 0x28) = uVar19;
    break;
  case 0x57:
    *(undefined8 *)(this + 0x20) = 0x3f8000003f800000;
    *(undefined4 *)(this + 0x28) = 0x3ecccccd;
    local_a0 = &DAT_016128e8;
    fVar21 = (float)RandomRangeFloat(-5.0,5.0);
    fVar18 = param_3 + 360.0;
    if (0.0 <= param_3) {
      fVar18 = param_3;
    }
    *(float *)(this + 0x1c) = param_3 + 90.0 + fVar21;
    if (360.0 <= fVar18) {
      fVar18 = fVar18 + -360.0;
    }
    fVar21 = (float)RandomRangeFloat(-20.0,20.0);
    fVar22 = (fVar18 * 3.1415927) / 180.0;
    fVar18 = cosf(fVar22);
    *(float *)(this + 0x14) = fVar21 + (param_4 / 0.2) * fVar18;
    fVar18 = (float)RandomRangeFloat(-20.0,20.0);
    goto LAB_00953138;
  case 0x58:
    uVar11 = 0x3fc00000;
    uVar19 = 0x3f000000;
    goto LAB_00955444;
  case 0x59:
    *(undefined4 *)(this + 0x20) = 0x3f800000;
    *(float *)(this + 0x1c) = param_3 + -90.0;
    *(undefined8 *)(this + 0x24) = 0x3ecccccd3f800000;
    local_a0 = &DAT_016128e8;
    fVar21 = (float)RandomRangeFloat(-5.0,5.0);
    fVar21 = fVar21 + param_3;
    fVar18 = fVar21 + 360.0;
    if (0.0 <= fVar21) {
      fVar18 = fVar21;
    }
    if (param_4 == -1.0) break;
    if (360.0 <= fVar18) {
      fVar18 = fVar18 + -360.0;
    }
    fVar21 = (float)RandomRangeFloat(-20.0,20.0);
    fVar22 = (fVar18 * 3.1415927) / 180.0;
    fVar18 = cosf(fVar22);
    *(float *)(this + 0x14) = fVar21 + (param_4 / 0.2) * fVar18;
    fVar18 = (float)RandomRangeFloat(-20.0,20.0);
    goto LAB_00953138;
  case 0x5b:
    *(float *)(this + 0x28) = param_4;
    local_a0 = &DAT_016128e8;
    uVar19 = Random(8);
    *(undefined4 *)(this + 0x34) = uVar19;
    *(undefined4 *)(this + 0x20) = 0x3dcccccd;
    uVar19 = RandomRangeFloat(-90.0,90.0);
    *(undefined4 *)(this + 0x24) = uVar19;
    uVar19 = RandomRangeFloat(-90.0,90.0);
    *(undefined4 *)(this + 0x1c) = uVar19;
    *(undefined4 *)(this + 0x18) = 0;
    if (3.0 < param_4) {
      lVar15 = GetCamera();
      uVar19 = RandomRangeFloat(*(float *)(lVar15 + 0x34) * -0.5,0.0);
      *(undefined4 *)(this + 0x18) = uVar19;
    }
    fVar18 = (float)RandomRangeFloat(-20.0,20.0);
    *(float *)(this + 0x14) = fVar18 + param_3;
    break;
  case 0x5c:
    *(undefined4 *)(this + 0x28) = 0x41200000;
    fVar21 = (param_3 * 3.1415927) / 180.0;
    local_a0 = &DAT_016128e8;
    fVar18 = cosf(fVar21);
    *(float *)(this + 0x14) = fVar18 * param_4;
    fVar18 = sinf(fVar21);
    *(float *)(this + 0x18) = fVar18 * param_4;
    *(undefined8 *)(this + 0x20) = 0x3f8000003e800000;
    pGVar13 = (GameLogicComponent *)GetGameLogic();
    local_180 = param_1;
    fStack_17c = param_2;
    FUN_010edbf8(&local_188,"audio/launch.wav",auStack_190);
    GameLogicComponent::PlayPositioned(pGVar13,&local_180,&local_188);
    if ((undefined8 *)(local_188 + -0x18) != &DAT_016128d0) {
      piVar17 = (int *)(local_188 + -8);
      do {
        iVar5 = *piVar17;
        cVar1 = '\x01';
        bVar4 = (bool)ExclusiveMonitorPass(piVar17,0x10);
        if (bVar4) {
          *piVar17 = iVar5 + -1;
          cVar1 = ExclusiveMonitorsStatus();
        }
      } while (cVar1 != '\0');
      if (iVar5 < 1) {
        operator_delete((undefined8 *)(local_188 + -0x18));
      }
    }
    uVar19 = RandomRangeFloat(0.0,360.0);
    *(undefined4 *)(this + 0x1c) = uVar19;
    break;
  case 0x5d:
    *(undefined4 *)(this + 0x1c) = 0;
    fVar18 = param_4;
    local_a0 = &DAT_016128e8;
    if (param_4 == 0.0) {
      fVar18 = (float)RandomRangeFloat(0.5,0.8);
    }
    *(float *)(this + 0x20) = fVar18;
    fVar18 = 1.0;
    if (param_5 != 0.0) {
      fVar18 = param_5;
    }
    *(float *)(this + 0x24) = fVar18;
    *(undefined4 *)(this + 0x28) = 0x3f800000;
    fVar18 = (float)RandomRangeFloat(-5.0,5.0);
    goto LAB_00953fe8;
  case 0x5f:
  case 0x98:
    uVar19 = 0;
    fVar18 = 1.0;
    if (param_7 != 0x98) {
      fVar18 = 0.0;
    }
    *(float *)(this + 0x28) = fVar18 + 1.0;
    local_a0 = &DAT_016128e8;
                    /* try { // try from 00952630 to 00a52677 has its CatchHandler @ 009523f4 */
    uVar20 = RandomRangeFloat(0.0,360.0);
    *(undefined4 *)(this + 0x1c) = uVar20;
    if (param_7 != 0x98) {
      uVar19 = 0x3f000000;
    }
    *(undefined4 *)(this + 0x20) = 0x3f800000;
    *(undefined4 *)(this + 0x24) = uVar19;
    iVar5 = Random(10);
    if (iVar5 == 0) {
      *(undefined4 *)(this + 0x38) = 0;
    }
    fVar21 = (param_3 * 3.1415927) / 180.0;
                    /* try { // try from 00952678 to 00a52683 has its CatchHandler @ 009526bc */
    fVar18 = cosf(fVar21);
                    /* try { // try from 00952684 to 00a526d3 has its CatchHandler @ 009523f4 */
    *(float *)(this + 0x14) = fVar18 * 10.0;
    fVar18 = sinf(fVar21);
    *(float *)(this + 0x18) = fVar18 * 10.0;
    uVar19 = Random(8);
    *(undefined4 *)(this + 0x34) = uVar19;
    pNVar14 = (NetObjectManager *)GetNetObjMgr();
    lVar15 = NetObjectManager::GetObjectByNetID(pNVar14,*(int *)(this + 0x38));
    if (lVar15 != 0) {
                    /* catch() { ... } // from try @ 009525bc with catch @ 009526bc
                       catch() { ... } // from try @ 009525e0 with catch @ 009526bc
                       catch() { ... } // from try @ 00952678 with catch @ 009526bc */
      *(float *)(this + 0x14) =
           *(float *)(this + 0x14) + (*(float *)(lVar15 + 0x130) - *(float *)(lVar15 + 0x13c) * 0.5)
      ;
      *(float *)(this + 0x18) =
           *(float *)(this + 0x18) + (*(float *)(lVar15 + 0x140) - *(float *)(lVar15 + 0x14c) * 0.5)
      ;
    }
    break;
  case 0x60:
  case 0x10d:
  case 0x11e:
    *(undefined4 *)(this + 0x28) = 0x40000000;
    local_a0 = &DAT_016128e8;
    uVar19 = Random(3);
                    /* try { // try from 00952200 to 00a5220b has its CatchHandler @ 00952288 */
    *(undefined4 *)(this + 0x34) = uVar19;
    *(undefined4 *)(this + 0x20) = 0x40000000;
    uVar19 = RandomRangeFloat(0.0,360.0);
    *(undefined4 *)(this + 0x1c) = uVar19;
    *(undefined4 *)(this + 0x24) = 0;
    this_00 = (ItemInfoManager *)GetItemInfoManager();
    uVar16 = (uint)param_4;
    if ((int)uVar16 < 0) {
      uVar16 = uVar16 + 1;
    }
    lVar15 = ItemInfoManager::GetItemByIDSafe(this_00,uVar16 | 1);
                    /* try { // try from 00952238 to 00a52267 has its CatchHandler @ 00952280 */
    if (lVar15 != 0) {
      iVar5 = Random(4);
      if (iVar5 == 0) {
        uVar19 = *(undefined4 *)(lVar15 + 0x98);
      }
      else {
        uVar19 = *(undefined4 *)(lVar15 + 0x94);
      }
      *(undefined4 *)(this + 0x38) = uVar19;
    }
    param_4 = (float)RandomRangeFloat(80.0,200.0);
    goto LAB_009556c0;
  case 99:
    *(undefined4 *)(this + 0x34) = 0;
    *(undefined8 *)(this + 0x24) = 0x4000000040000000;
    *(undefined8 *)(this + 0x1c) = 0x3f80000000000000;
    local_a0 = &DAT_016128e8;
    param_4 = (float)RandomRangeFloat(60.0,200.0);
    goto LAB_009556c0;
  case 100:
    *(undefined4 *)(this + 0x28) = 0x3f800000;
    local_a0 = &DAT_016128e8;
    uVar19 = Random(2);
    fVar18 = 3.14159;
    *(undefined4 *)(this + 0x34) = uVar19;
    *(undefined4 *)(this + 0x20) = 0x3f800000;
    *(undefined4 *)(this + 0x24) = 0x3f800000;
    goto LAB_00955230;
  case 0x65:
    *(undefined4 *)(this + 0x24) = 0x3f800000;
    *(undefined4 *)(this + 0x28) = 0x3f000000;
    *(undefined4 *)(this + 0x20) = 0x3f000000;
    *(undefined4 *)(this + 0x18) = 0x43160000;
    break;
  case 0x68:
    *(undefined4 *)(this + 0x28) = 0x3e800000;
    fVar21 = (param_3 * 3.14159) / 180.0;
    local_a0 = &DAT_016128e8;
    fVar18 = cosf(fVar21);
    *(float *)(this + 0x14) = param_4 * 4.0 * fVar18;
    fVar18 = sinf(fVar21);
    fVar18 = fVar18 * param_4 * 4.0;
    uVar11 = 0x3f8000003f800000;
LAB_00954c44:
    *(float *)(this + 0x18) = fVar18;
    *(undefined8 *)(this + 0x20) = uVar11;
    break;
  case 0x69:
    *(undefined4 *)(this + 0x28) = 0x3e800000;
    fVar21 = (param_3 * 3.14159) / 180.0;
    local_a0 = &DAT_016128e8;
    fVar18 = cosf(fVar21);
    *(float *)(this + 0x14) = param_4 * 4.0 * fVar18;
    fVar18 = sinf(fVar21);
    *(float *)(this + 0x18) = fVar18 * param_4 * 4.0;
    *(undefined8 *)(this + 0x20) = 0x3f8000003e4ccccd;
    uVar19 = RandomRangeFloat(0.0,360.0);
    *(undefined4 *)(this + 0x1c) = uVar19;
    break;
  case 0x6a:
    *(undefined4 *)(this + 0x28) = 0x40400000;
    *(undefined8 *)(this + 0x20) = 0x3f8000003f333333;
    local_a0 = &DAT_016128e8;
    uVar19 = RandomRangeFloat(-40.0,40.0);
    *(undefined4 *)(this + 0x14) = uVar19;
    *(undefined4 *)(this + 0x18) = 0xc1a00000;
    if (param_4 != 0.0) break;
    pGVar13 = (GameLogicComponent *)GetGameLogic();
    local_f0 = param_1;
    fStack_ec = param_2;
    FUN_010edbf8(&local_f8,"audio/skel.wav",auStack_100);
    GameLogicComponent::PlayPositioned(pGVar13,&local_f0,&local_f8);
    puVar10 = (undefined8 *)(local_f8 + -0x18);
    if (puVar10 == &DAT_016128d0) break;
    piVar17 = (int *)(local_f8 + -8);
    do {
      iVar5 = *piVar17;
      cVar1 = '\x01';
      bVar4 = (bool)ExclusiveMonitorPass(piVar17,0x10);
      if (bVar4) {
        *piVar17 = iVar5 + -1;
        cVar1 = ExclusiveMonitorsStatus();
      }
    } while (cVar1 != '\0');
    goto LAB_00955490;
  case 0x6c:
    *(undefined4 *)(this + 0x34) = 0;
    *(undefined4 *)(this + 0x28) = 0x40400000;
    *(undefined4 *)(this + 0x20) = 0;
    break;
  case 0x6f:
    local_a0 = &DAT_016128e8;
    pNVar14 = (NetObjectManager *)GetNetObjMgr();
    lVar15 = NetObjectManager::GetObjectByNetID(pNVar14,*(int *)(this + 0x38));
    if (lVar15 != 0) {
      *(undefined4 *)(this + 0xc) = *(undefined4 *)(lVar15 + 8);
      *(undefined4 *)(this + 0x10) = *(undefined4 *)(lVar15 + 0xc);
    }
    *(undefined4 *)(this + 0x28) = 0x40400000;
    *(undefined4 *)(this + 0x20) = 0;
    uVar19 = RandomRangeFloat(-10.0,10.0);
    *(undefined4 *)(this + 0x14) = uVar19;
    uVar19 = RandomRangeFloat(-10.0,10.0);
    *(undefined4 *)(this + 0x18) = uVar19;
    break;
  case 0x70:
  case 0x71:
  case 0xca:
    local_a0 = &DAT_016128e8;
    uVar19 = RandomRangeFloat(0.0,360.0);
    *(undefined4 *)(this + 0x28) = 0x3f800000;
                    /* catch() { ... } // from try @ 009521a4 with catch @ 009521d8 */
    *(undefined4 *)(this + 0x1c) = uVar19;
                    /* catch() { ... } // from try @ 00951f54 with catch @ 009521dc */
    fVar18 = 3.1415927;
    *(undefined4 *)(this + 0x20) = 0x40000000;
LAB_00955230:
    param_3 = param_3 * fVar18;
LAB_00955234:
    param_3 = param_3 / 180.0;
    fVar18 = cosf(param_3);
    fVar18 = fVar18 * param_4;
    goto LAB_009556e8;
  case 0x72:
    if (1.0 <= param_4) {
      if (param_4 < 2.0) {
        uVar19 = 0xffff00;
        goto LAB_009553e0;
      }
      if (param_4 < 3.0) {
        uVar19 = 0xff0000;
        goto LAB_009553e0;
      }
      *(undefined4 *)(this + 0x34) = 0;
      local_a0 = &DAT_016128e8;
      pGVar13 = (GameLogicComponent *)GetGameLogic();
      local_d8 = param_1;
      fStack_d4 = param_2;
      FUN_010edbf8(&local_e0,"audio/magic.wav",auStack_e8);
      GameLogicComponent::PlayPositioned(pGVar13,&local_d8,&local_e0);
      if ((undefined8 *)(local_e0 + -0x18) != &DAT_016128d0) {
        piVar17 = (int *)(local_e0 + -8);
        do {
          iVar5 = *piVar17;
          cVar1 = '\x01';
          bVar4 = (bool)ExclusiveMonitorPass(piVar17,0x10);
          if (bVar4) {
            *piVar17 = iVar5 + -1;
            cVar1 = ExclusiveMonitorsStatus();
          }
        } while (cVar1 != '\0');
        if (iVar5 < 1) {
          operator_delete((undefined8 *)(local_e0 + -0x18));
        }
      }
    }
    else {
      uVar19 = 0xff00;
LAB_009553e0:
      *(undefined4 *)(this + 0x34) = uVar19;
      local_a0 = &DAT_016128e8;
    }
    if (0.1 < ABS(param_3)) {
      fVar21 = (param_3 * 3.1415927) / 180.0;
      fVar18 = cosf(fVar21);
      *(float *)(this + 0x14) = fVar18 * 10.0;
      fVar18 = sinf(fVar21);
      *(float *)(this + 0x18) = fVar18 * 10.0;
    }
    uVar11 = 0x3f8000003dcccccd;
    uVar19 = 0x40000000;
    goto LAB_00955444;
  case 0x73:
  case 0x80:
    *(undefined4 *)(this + 0x34) = 0;
    *(float *)(this + 0x1c) = param_3;
    *(undefined4 *)(this + 0x20) = 0x3f800000;
    *(undefined4 *)(this + 0x28) = 0x3f333333;
    local_a0 = &DAT_016128e8;
    fVar21 = (float)RandomRangeFloat(-5.0,5.0);
    fVar21 = fVar21 + param_3;
    fVar18 = fVar21 + 360.0;
    if (0.0 <= fVar21) {
      fVar18 = fVar21;
    }
    if (360.0 <= fVar18) {
      fVar18 = fVar18 + -360.0;
    }
    fVar21 = (float)RandomRangeFloat(-20.0,20.0);
    fVar22 = (fVar18 * 3.1415927) / 180.0;
    fVar18 = cosf(fVar22);
    *(float *)(this + 0x14) = fVar21 + (param_4 / 0.2) * fVar18;
    fVar18 = (float)RandomRangeFloat(-20.0,20.0);
LAB_00953138:
    fVar21 = sinf(fVar22);
    *(float *)(this + 0x18) = fVar18 + (param_4 / 0.2) * fVar21;
    break;
  case 0x75:
  case 0x76:
    this[0x3c] = (Particle)0x0;
    local_a0 = &DAT_016128e8;
    fVar18 = (float)RandomRangeFloat(0.0,6.0);
    if (1.0 <= fVar18) {
      if (2.0 <= fVar18) {
        if (3.0 <= fVar18) {
          if (4.0 <= fVar18) {
            if (5.0 <= fVar18) {
              uVar19 = 0xff0000ff;
            }
            else {
              uVar19 = 0xff00ffff;
            }
          }
          else {
            uVar19 = 0xffff00ff;
          }
        }
        else {
          uVar19 = 0xff00ff;
        }
      }
      else {
        uVar19 = 0xffffff;
      }
    }
    else {
      uVar19 = 0xffff;
    }
    *(undefined4 *)(this + 0x34) = uVar19;
    uVar19 = RandomRangeFloat(0.0,360.0);
    *(undefined4 *)(this + 0x1c) = uVar19;
    *(undefined4 *)(this + 0x20) = 0;
    if (param_5 == 1.0) {
      *(undefined4 *)(this + 0x28) = 0x40000000;
    }
    else {
      uVar19 = RandomRangeFloat(20.0,30.0);
      *(undefined4 *)(this + 0x28) = uVar19;
    }
    uVar19 = RandomRangeFloat(0.25,0.75);
    *(undefined4 *)(this + 0x24) = uVar19;
    param_3 = (float)RandomRangeFloat(0.0,360.0);
    param_4 = (float)RandomRangeFloat(0.0,100.0);
    goto LAB_009556c0;
  case 0x78:
    *(undefined4 *)(this + 0x20) = 0x3f800000;
    *(undefined4 *)(this + 0x24) = 0x3f800000;
    *(undefined4 *)(this + 0x28) = 0x3f000000;
    fVar21 = (param_3 * 3.1415927) / 180.0;
    local_a0 = &DAT_016128e8;
    fVar18 = cosf(fVar21);
    *(float *)(this + 0x14) = fVar18 * 40.0;
    fVar18 = sinf(fVar21);
    *(float *)(this + 0x18) = fVar18 * 40.0;
    uVar19 = RandomRangeFloat(0.0,360.0);
    *(undefined4 *)(this + 0x1c) = uVar19;
    break;
  case 0x7c:
    local_a0 = &DAT_016128e8;
    param_3 = (float)RandomRangeFloat(0.0,360.0);
    *(undefined4 *)(this + 0x20) = 0x3f800000;
    *(undefined4 *)(this + 0x28) = 0x3f800000;
    uVar19 = RandomRangeFloat(-720.0,720.0);
    *(undefined4 *)(this + 0x24) = uVar19;
    param_3 = param_3 * 3.1415927;
LAB_009548f0:
    param_3 = param_3 / 180.0;
    fVar18 = cosf(param_3);
    fVar21 = 60.0;
LAB_00954cd0:
    *(float *)(this + 0x14) = fVar18 * fVar21;
    fVar18 = sinf(param_3);
    *(float *)(this + 0x18) = fVar18 * fVar21;
    break;
  case 0x7e:
    *(undefined4 *)(this + 0x28) = 0x3f800000;
    *(undefined4 *)(this + 0x20) = 0x3f800000;
    local_a0 = &DAT_016128e8;
    uVar19 = Random(4);
    *(undefined4 *)(this + 0x34) = uVar19;
    uVar19 = RandomRangeFloat(0.0,360.0);
    *(undefined4 *)(this + 0x1c) = uVar19;
    uVar19 = RandomRangeFloat(1.0,1.5);
    *(undefined4 *)(this + 0x24) = uVar19;
    break;
  case 0x7f:
    local_a0 = &DAT_016128e8;
    pNVar14 = (NetObjectManager *)GetNetObjMgr();
    lVar15 = NetObjectManager::GetObjectByNetID(pNVar14,*(int *)(this + 0x38));
    if (lVar15 != 0) {
      *(undefined4 *)(this + 0xc) = *(undefined4 *)(lVar15 + 0x1698);
      *(undefined4 *)(this + 0x10) = *(undefined4 *)(lVar15 + 0x169c);
    }
    *(undefined4 *)(this + 0x28) = 0x3f000000;
    *(undefined4 *)(this + 0x20) = 0x3f800000;
    uVar19 = RandomRangeFloat(-20.0,20.0);
    *(undefined4 *)(this + 0x14) = uVar19;
    uVar19 = RandomRangeFloat(-20.0,10.0);
    *(undefined4 *)(this + 0x18) = uVar19;
    break;
  case 0x82:
    *(undefined8 *)(this + 0x24) = 0x3f8000003e99999a;
    if ((270.0 <= param_3) || (param_3 <= 90.0)) {
      local_a0 = &DAT_016128e8;
      uVar19 = RandomRangeFloat(0.0,720.0);
    }
    else {
      local_a0 = &DAT_016128e8;
      uVar19 = RandomRangeFloat(-720.0,0.0);
    }
    *(undefined4 *)(this + 0x20) = uVar19;
    fVar21 = (param_3 * 3.1415927) / 180.0;
    fVar18 = cosf(fVar21);
    *(float *)(this + 0x14) = fVar18 * param_4;
    fVar18 = sinf(fVar21);
    *(float *)(this + 0x18) = fVar18 * param_4 + -50.0;
    uVar19 = RandomRangeFloat(0.0,360.0);
    *(undefined4 *)(this + 0x1c) = uVar19;
    break;
  case 0x84:
  case 0x94:
    *(undefined4 *)(this + 0x28) = 0x40a00000;
    *(undefined8 *)(this + 0x20) = 0x40c00000;
    local_a0 = &DAT_016128e8;
    lVar15 = GetApp();
    if (*(int *)(lVar15 + 0x1128) < 0x1c) {
      param_4 = (float)(int)param_4;
    }
    *(float *)(this + 0x38) = param_4;
    *(undefined8 *)(this + 0x14) = 0;
    break;
  case 0x86:
    *(undefined4 *)(this + 0x28) = 0x3e800000;
    *(undefined4 *)(this + 0x20) = 0x3e800000;
    *(undefined4 *)(this + 0x24) = 0x3f800000;
    fVar21 = (param_3 * 3.14159) / 180.0;
    local_a0 = &DAT_016128e8;
    fVar18 = cosf(fVar21);
    *(float *)(this + 0x14) = fVar18 * param_4 * 4.0 * 0.25;
    fVar18 = sinf(fVar21);
    *(float *)(this + 0x18) = fVar18 * param_4 * 4.0 * 0.25;
    break;
  case 0x87:
    goto switchD_00951bd8_caseD_87;
  case 0x8a:
    *(undefined4 *)(this + 0x28) = 0x3e800000;
    fVar21 = (param_3 * 3.14159) / 180.0;
    local_a0 = &DAT_016128e8;
    fVar18 = cosf(fVar21);
    *(float *)(this + 0x14) = param_4 * 4.0 * fVar18;
    fVar18 = sinf(fVar21);
    *(float *)(this + 0x18) = fVar18 * param_4 * 4.0;
    *(undefined4 *)(this + 0x20) = 0x3f800000;
    uVar19 = RandomRangeFloat(0.0,360.0);
    *(undefined4 *)(this + 0x1c) = uVar19;
    break;
  case 0x8f:
  case 0x91:
  case 0x92:
  case 0x93:
  case 0xb8:
  case 0xd1:
  case 0xd9:
  case 0xf4:
    local_a0 = &DAT_016128e8;
    uVar19 = RandomRangeFloat(0.0,360.0);
    *(undefined4 *)(this + 0x1c) = uVar19;
    puVar3 = local_a0;
    goto switchD_00951bd8_caseD_f;
  case 0x99:
    *(undefined4 *)(this + 0x28) = 0x3f800000;
    fVar21 = param_3 * 32.0 + 16.0;
    fVar18 = param_4 * 32.0 + 16.0;
    local_1d8 = param_1;
    fStack_1d4 = param_2;
    local_1d0 = fVar21;
    fStack_1cc = fVar18;
    local_a0 = &DAT_016128e8;
    uVar19 = AngleBetweenPointsInDegrees(&local_1d0,&local_1d8);
    *(undefined4 *)(this + 0x1c) = uVar19;
    local_1e8 = fVar21;
    fStack_1e4 = fVar18;
    local_1e0 = param_1;
    fStack_1dc = param_2;
    fVar18 = (float)CL_Vec2<float>::distance((CL_Vec2<float> *)&local_1e0,(CL_Vec2 *)&local_1e8);
    *(undefined4 *)(this + 0x24) = 0x3f800000;
    *(float *)(this + 0x20) = fVar18 * 0.03125;
    break;
  case 0x9a:
  case 0xff:
    *(undefined4 *)(this + 0x28) = 0x3f000000;
    fVar21 = (param_3 * 3.14159) / 180.0;
    local_a0 = &DAT_016128e8;
    fVar18 = cosf(fVar21);
    param_4 = param_4 + param_4;
    *(float *)(this + 0x14) = -(param_4 * fVar18);
    fVar21 = sinf(fVar21);
    *(float *)(this + 0x18) = -(fVar21 * param_4);
    *(float *)(this + 0xc) = param_1 - param_4 * fVar18 * -0.5;
    *(float *)(this + 0x10) = param_2 - fVar21 * param_4 * -0.5;
    *(undefined8 *)(this + 0x20) = 0x3f8000003dcccccd;
    break;
  case 0x9f:
    local_a0 = &DAT_016128e8;
    uVar19 = RandomRangeFloat(0.0,360.0);
    *(undefined4 *)(this + 0x1c) = uVar19;
    *(undefined4 *)(this + 0x34) = 0;
    *(undefined4 *)(this + 0x28) = 0x3e800000;
    goto LAB_00951d40;
  case 0xa0:
  case 0xa1:
  case 0xaf:
  case 0x115:
  case 0x116:
  case 0x117:
    *(undefined4 *)(this + 0x28) = 0x3e800000;
    *(undefined4 *)(this + 0x20) = 0x3f800000;
    local_a0 = &DAT_016128e8;
LAB_00951d40:
    param_3 = (param_3 * 3.14159) / 180.0;
    fVar18 = cosf(param_3);
    param_4 = param_4 * 4.0;
    goto LAB_009556e4;
  case 0xa3:
    *(undefined4 *)(this + 0x28) = 0x3e800000;
    fVar21 = (param_3 * 3.14159) / 180.0;
    *(undefined4 *)(this + 0x34) = 0;
    *(undefined4 *)(this + 0x20) = 0x3f800000;
    *(undefined4 *)(this + 0x24) = 0x3dcccccd;
    local_a0 = &DAT_016128e8;
    fVar18 = cosf(fVar21);
    param_4 = param_4 * 4.0;
LAB_00955348:
    fVar18 = fVar18 * param_4;
    goto LAB_0095534c;
  case 0xa4:
    local_a0 = &DAT_016128e8;
    uVar19 = RandomRangeFloat(0.0,360.0);
    *(undefined4 *)(this + 0x1c) = uVar19;
    fVar21 = (param_3 * 3.1415927) / 180.0;
    fVar18 = cosf(fVar21);
    *(float *)(this + 0x14) = fVar18 * 200.0;
    fVar18 = sinf(fVar21);
    *(float *)(this + 0x20) = param_3;
    *(float *)(this + 0x24) = param_4;
    *(float *)(this + 0x18) = fVar18 * 200.0;
    *(undefined4 *)(this + 0x28) = 0x3f000000;
    break;
  case 0xa5:
    uVar11 = 0x3dcccccd3dcccccd;
    uVar19 = 0x3ecccccd;
    goto LAB_00955444;
  case 0xa6:
    local_a0 = &DAT_016128e8;
    uVar19 = RandomRangeFloat(0.0,360.0);
    *(undefined4 *)(this + 0x1c) = uVar19;
    fVar21 = (param_3 * 3.1415927) / 180.0;
    fVar18 = cosf(fVar21);
    *(float *)(this + 0x14) = fVar18 * 200.0;
    fVar18 = sinf(fVar21);
    *(float *)(this + 0x20) = param_3;
    *(float *)(this + 0x24) = param_4;
    *(float *)(this + 0x18) = fVar18 * 200.0;
    *(undefined4 *)(this + 0x28) = 0x3f000000;
    iVar5 = Random(3);
    if (iVar5 == 2) {
      *(undefined4 *)(this + 0x34) = 0x4061f2ff;
    }
    else if (iVar5 == 1) {
      *(undefined4 *)(this + 0x34) = 0xed79edff;
    }
    else if (iVar5 == 0) {
      *(undefined4 *)(this + 0x34) = 0x4caeeff;
    }
    break;
  case 0xa9:
    *(undefined4 *)(this + 0x20) = 0x3f800000;
    *(undefined4 *)(this + 0x28) = 0x3f000000;
    break;
  case 0xab:
  case 0xac:
  case 0xad:
    *(float *)(this + 0x20) = param_4;
    *(int *)(this + 0x34) = (int)param_3;
    local_a0 = &DAT_016128e8;
                    /* try { // try from 00952268 to 00a5228b has its CatchHandler @ 00951e00 */
    uVar19 = RandomRangeFloat(-20.0,20.0);
                    /* catch() { ... } // from try @ 00951ef8 with catch @ 00952270 */
                    /* catch() { ... } // from try @ 00951fcc with catch @ 00952274 */
                    /* catch() { ... } // from try @ 00951ec0 with catch @ 00952278 */
    *(undefined4 *)(this + 0x14) = uVar19;
                    /* catch() { ... } // from try @ 00951f94 with catch @ 0095227c */
    *(undefined4 *)(this + 0x18) = 0xc2480000;
                    /* catch() { ... } // from try @ 00952238 with catch @ 00952280 */
    *(undefined8 *)(this + 0x24) = 0x400000003f800000;
                    /* catch() { ... } // from try @ 0095216c with catch @ 00952284 */
    break;
  case 0xb0:
    *(undefined4 *)(this + 0x1c) = 0;
    local_a0 = &DAT_016128e8;
LAB_00954800:
    *(undefined4 *)(this + 0x28) = 0x3f000000;
    break;
  case 0xb1:
    local_a0 = &DAT_016128e8;
    uVar19 = Random(2);
    *(undefined4 *)(this + 0x34) = uVar19;
    *(undefined8 *)(this + 0x20) = 0x3c23d70a3dcccccd;
    *(undefined4 *)(this + 0x28) = 0x3f800000;
    uVar19 = RandomRangeFloat(-5.0,5.0);
    *(undefined4 *)(this + 0x14) = uVar19;
    uVar19 = RandomRangeFloat(-5.0,5.0);
    *(undefined4 *)(this + 0x18) = uVar19;
    break;
  case 0xb2:
    local_a0 = &DAT_016128e8;
    uVar19 = Random(2);
    *(undefined4 *)(this + 0x34) = uVar19;
    *(undefined8 *)(this + 0x20) = 0x3c23d70a3dcccccd;
    *(undefined4 *)(this + 0x28) = 0x3f800000;
    uVar19 = RandomRangeFloat(-60.0,60.0);
    *(undefined4 *)(this + 0x1c) = uVar19;
    uVar19 = RandomRangeFloat(0.01,0.3);
    *(undefined4 *)(this + 0x2c) = uVar19;
    uVar19 = RandomRangeFloat(-5.0,5.0);
    *(undefined4 *)(this + 0x14) = uVar19;
    uVar19 = RandomRangeFloat(-5.0,5.0);
    *(undefined4 *)(this + 0x18) = uVar19;
    break;
  case 0xb3:
    *(float *)(this + 0x30) = param_2;
    *(undefined4 *)(this + 0x24) = 0x3c23d70a;
    *(undefined4 *)(this + 0x28) = 0x3f800000;
    if (param_4 == 0.0) {
      *(float *)(this + 0x10) = param_2 + -32.0;
    }
    break;
  case 0xb4:
  case 0xe6:
    *(undefined8 *)(this + 0x24) = 0x3f8000003c23d70a;
    local_a0 = &DAT_016128e8;
    uVar19 = RandomRangeFloat(-5.0,5.0);
    *(undefined4 *)(this + 0x14) = uVar19;
    uVar19 = RandomRangeFloat(-5.0,5.0);
    *(undefined4 *)(this + 0x18) = uVar19;
    break;
  case 0xb5:
    uVar11 = 0x3dcccccd3f800000;
    uVar19 = 0x3f800000;
    local_a0 = &DAT_016128e8;
LAB_00955444:
    *(undefined8 *)(this + 0x20) = uVar11;
    *(undefined4 *)(this + 0x28) = uVar19;
    break;
  case 0xb6:
    *(undefined4 *)(this + 0x28) = 0x3f000000;
    fVar21 = (param_3 * 3.1415927) / 180.0;
    local_a0 = &DAT_016128e8;
    fVar18 = cosf(fVar21);
    *(float *)(this + 0x14) = (param_4 + param_4) * fVar18;
    fVar18 = sinf(fVar21);
    *(float *)(this + 0x18) = fVar18 * (param_4 + param_4);
    *(undefined4 *)(this + 0x24) = 0;
    break;
  case 0xb7:
    local_a0 = &DAT_016128e8;
    iVar5 = RandomRange(0,0x80);
    iVar8 = RandomRange(200,0xff);
    iVar6 = RandomRange(0,0x80);
    iVar7 = RandomRange(0xdc,0x100);
    *(int *)(this + 0x38) = iVar8 * 0x10000 + iVar5 * 0x100 + iVar6 * 0x1000000 + iVar7;
    uVar19 = RandomRangeFloat(2.0,3.0);
    *(undefined4 *)(this + 0x20) = uVar19;
    *(undefined4 *)(this + 0x28) = 0x3f800000;
    if (param_4 != 1.0) {
      param_4 = (float)RandomRangeFloat(10.0,100.0);
      local_94[0] = param_4;
      fVar18 = (float)RandomRangeFloat(-20.0,20.0);
      fVar18 = fVar18 + param_3 + 180.0;
      if (360.0 <= fVar18) {
        fVar18 = fVar18 + -360.0;
      }
      fVar21 = fVar18 + 360.0;
      if (0.0 <= fVar18) {
        fVar21 = fVar18;
      }
      fVar21 = (fVar21 * 3.1415927) / 180.0;
      fVar18 = cosf(fVar21);
      goto LAB_00955348;
    }
    param_4 = (float)RandomRangeFloat(10.0,100.0);
    goto LAB_009556c0;
  case 0xb9:
    *(undefined4 *)(this + 0x28) = 0x3f000000;
    *(undefined8 *)(this + 0x20) = 0x3c23d70a00000000;
    break;
  case 0xba:
    *(undefined4 *)(this + 0x28) = 0x3f000000;
    fVar21 = (param_3 * 3.1415927) / 180.0;
    *(undefined4 *)(this + 0x20) = 0x3c23d70a;
    *(undefined4 *)(this + 0x24) = 0x3c23d70a;
    local_a0 = &DAT_016128e8;
    fVar18 = cosf(fVar21);
    *(float *)(this + 0x14) = fVar18 * (param_4 + param_4);
    fVar18 = sinf(fVar21);
    *(float *)(this + 0x18) = (param_4 + param_4) * fVar18;
    uVar19 = RandomRangeFloat(0.0,360.0);
    *(undefined4 *)(this + 0x1c) = uVar19;
    break;
  case 0xbd:
  case 0xd3:
    *(undefined4 *)(this + 0x28) = 0x3f000000;
    local_a0 = &DAT_016128e8;
    uVar19 = Random(2);
    *(undefined4 *)(this + 0x34) = uVar19;
    break;
  case 0xbf:
  case 0xd0:
  case 0xf7:
    local_a0 = &DAT_016128e8;
                    /* catch() { ... } // from try @ 00952200 with catch @ 00952288 */
    pGVar13 = (GameLogicComponent *)GetGameLogic();
    local_c0 = param_1;
    fStack_bc = param_2;
    FUN_010edbf8(&local_c8,"audio/mlaunch.wav",auStack_d0);
    GameLogicComponent::PlayPositioned(pGVar13,&local_c0,&local_c8);
    if ((undefined8 *)(local_c8 + -0x18) != &DAT_016128d0) {
      piVar17 = (int *)(local_c8 + -8);
      do {
        iVar5 = *piVar17;
        cVar1 = '\x01';
        bVar4 = (bool)ExclusiveMonitorPass(piVar17,0x10);
        if (bVar4) {
          *piVar17 = iVar5 + -1;
          cVar1 = ExclusiveMonitorsStatus();
        }
      } while (cVar1 != '\0');
      if (iVar5 < 1) {
        operator_delete((undefined8 *)(local_c8 + -0x18));
      }
    }
    fVar18 = *(float *)(this + 0x20);
                    /* try { // try from 009522d4 to 00a52307 has its CatchHandler @ 009522d4
                       catch() { ... } // from try @ 009522d4 with catch @ 009522d4
                       catch() { ... } // from try @ 00952314 with catch @ 009522d4 */
    fVar22 = (param_3 * 3.1415927) / 180.0;
    *(undefined4 *)(this + 0x24) = 0;
    *(undefined4 *)(this + 0x28) = 0x41f00000;
    *(float *)(this + 0x20) = fVar18 / 0.2;
    fVar21 = cosf(fVar22);
                    /* try { // try from 00952308 to 00a52313 has its CatchHandler @ 0095238c */
    fVar23 = (fVar18 / 0.2) * 0.25;
    fVar21 = fVar23 * fVar21;
                    /* try { // try from 00952314 to 00a523f3 has its CatchHandler @ 009522d4 */
    *(float *)(this + 0x14) = fVar21;
    fVar18 = sinf(fVar22);
    *(float *)(this + 0x18) = fVar18 * fVar23;
    if (fVar21 < 0.0) {
      *(undefined4 *)(this + 0x34) = 1;
    }
    break;
  case 0xc0:
    *(undefined4 *)(this + 0x24) = 0x3f800000;
    *(undefined4 *)(this + 0x28) = 0x3f000000;
    *(float *)(this + 0x20) = param_4 * 0.03125;
    local_a0 = &DAT_016128e8;
    uVar19 = Random(8);
    *(undefined4 *)(this + 0x34) = uVar19;
    break;
  case 0xc1:
    local_a0 = &DAT_016128e8;
    InitGhostCaptureDockParticle(this,64.0,96.0,local_94);
    break;
  case 0xc2:
    fVar18 = -96.0;
    uVar19 = 0x40000000;
    uVar20 = 0x43c00000;
    goto LAB_00954598;
  case 0xc4:
    *(undefined8 *)(this + 0x24) = 0x3f00000000000000;
    break;
  case 0xc5:
    local_a0 = &DAT_016128e8;
    fVar18 = (float)RandomRangeFloat(0.0,1.0);
    *(float *)(this + 0x28) = fVar18 + 2.0;
    *(undefined4 *)(this + 0x20) = 0;
    if (param_3 < -9.9) {
      RandomRangeFloat(0.0,360.0);
      *(undefined4 *)(this + 0x20) = 0x3f800000;
    }
    *(undefined4 *)(this + 0x14) = 0;
    *(undefined4 *)(this + 0x18) = 0;
    *(float *)(this + 0x2c) = param_1;
    *(float *)(this + 0x30) = param_2;
    RandomRangeFloat(param_1 + -16.0,param_1 + 16.0);
    RandomRangeFloat(param_2 + -16.0,param_2 + 16.0);
    uVar19 = RandomRangeFloat(-180.0,180.0);
    *(undefined4 *)(this + 0x24) = uVar19;
    uVar19 = Random(2);
    *(undefined4 *)(this + 0x34) = uVar19;
    break;
  case 0xc6:
    *(undefined4 *)(this + 0x28) = 0x40000000;
    *(undefined8 *)(this + 0x20) = 0x3f80000000000000;
    local_a0 = &DAT_016128e8;
    pGVar13 = (GameLogicComponent *)GetGameLogic();
    local_a8 = param_1;
    fStack_a4 = param_2;
    FUN_010edbf8(&local_b0,"audio/choir.wav",auStack_b8);
    GameLogicComponent::PlayPositioned(pGVar13,&local_a8,&local_b0);
    puVar10 = (undefined8 *)(local_b0 + -0x18);
    if (puVar10 == &DAT_016128d0) break;
    piVar17 = (int *)(local_b0 + -8);
    do {
      iVar5 = *piVar17;
      cVar1 = '\x01';
      bVar4 = (bool)ExclusiveMonitorPass(piVar17,0x10);
      if (bVar4) {
        *piVar17 = iVar5 + -1;
        cVar1 = ExclusiveMonitorsStatus();
      }
    } while (cVar1 != '\0');
    goto LAB_00955490;
  case 199:
    local_a0 = &DAT_016128e8;
    uVar19 = RandomRangeFloat(-5.0,5.0);
    *(undefined4 *)(this + 0x14) = uVar19;
    uVar19 = RandomRangeFloat(-5.0,5.0);
    *(undefined4 *)(this + 0x18) = uVar19;
    *(undefined4 *)(this + 0x20) = 0;
    *(undefined4 *)(this + 0x28) = 0x3f800000;
    break;
  case 0xcd:
    *(float *)(this + 0x28) = param_4;
    *(int *)(this + 0x34) = (int)-param_5;
    local_a0 = &DAT_016128e8;
    fVar18 = (float)RandomRangeFloat(30.0,60.0);
    fVar22 = (param_3 * 3.1415927) / 180.0;
    local_94[0] = fVar18;
    fVar21 = cosf(fVar22);
    *(float *)(this + 0x14) = fVar18 * fVar21;
    fVar21 = sinf(fVar22);
    *(float *)(this + 0x18) = fVar21 * fVar18;
    *(undefined4 *)(this + 0x20) = 0x3e4ccccd;
    break;
  case 0xce:
    *(undefined4 *)(this + 0x28) = 0x3f000000;
    fVar21 = (param_3 * 3.1415927) / 180.0;
    local_a0 = &DAT_016128e8;
    fVar18 = cosf(fVar21);
    *(float *)(this + 0x14) = fVar18 * param_4;
    fVar18 = sinf(fVar21);
    *(float *)(this + 0x18) = fVar18 * param_4;
    uVar19 = RandomRangeFloat(0.0,360.0);
    *(undefined4 *)(this + 0x1c) = uVar19;
    iVar5 = Random(2);
    if (iVar5 != 0) {
      *(undefined4 *)(this + 0x34) = 1;
    }
    uVar19 = RandomRangeFloat(0.1,0.3);
    *(undefined4 *)(this + 0x20) = uVar19;
    break;
  case 0xd2:
    *(undefined4 *)(this + 0x28) = 0x3f000000;
    fVar21 = (param_3 * 3.14159) / 180.0;
    local_a0 = &DAT_016128e8;
    fVar18 = cosf(fVar21);
    *(float *)(this + 0x14) = fVar18 * param_4;
    fVar18 = sinf(fVar21);
    *(float *)(this + 0x18) = fVar18 * param_4;
    uVar19 = RandomRangeFloat(0.0,360.0);
    *(undefined4 *)(this + 0x1c) = uVar19;
    uVar19 = RandomRangeFloat(-1080.0,1080.0);
    *(undefined4 *)(this + 0x24) = uVar19;
    goto LAB_00954570;
  case 0xd4:
  case 0x114:
    uVar19 = 0x3f000000;
    goto LAB_00953d04;
  case 0xd5:
    local_a0 = &DAT_016128e8;
    fVar18 = (float)RandomRangeFloat(-20.0,20.0);
    *(float *)(this + 0x1c) = fVar18 + param_3;
    fVar21 = (float)RandomRangeFloat(100.0,300.0);
                    /* try { // try from 00954264 to 00a54287 has its CatchHandler @ 0095405c */
                    /* catch() { ... } // from try @ 009540d8 with catch @ 00954268 */
    fVar22 = ((fVar18 + param_3) * 3.1415927) / 180.0;
    local_94[0] = fVar21;
    fVar18 = cosf(fVar22);
    *(float *)(this + 0x14) = fVar21 * fVar18;
    fVar18 = sinf(fVar22);
    *(float *)(this + 0x18) = fVar18 * fVar21;
    *(undefined4 *)(this + 0x24) = 0x3dcccccd;
    iVar5 = Random(3);
    *(int *)(this + 0x34) = iVar5;
    if (iVar5 == 1) {
      iVar5 = RandomRange(0,0x100);
      iVar8 = RandomRange(0,0x100);
      uVar16 = iVar5 * 0x100 + iVar8 * 0x1000000 + 0xff0000U | 0xff;
    }
    else if (iVar5 == 0) {
      iVar5 = RandomRange(0,0x100);
      iVar8 = RandomRange(0,0x100);
      uVar16 = (iVar5 << 0x10 | 0xff00U) + iVar8 * 0x1000000 | 0xff;
    }
    else {
      iVar5 = RandomRange(0,0x100);
      iVar8 = RandomRange(0,0x100);
      uVar16 = (iVar5 * 0x100 + iVar8 * 0x10000) - 0xffff01;
    }
    *(uint *)(this + 0x34) = uVar16;
    *(undefined4 *)(this + 0x28) = 0x40400000;
    break;
  case 0xd8:
    *(undefined4 *)(this + 0x28) = 0x3ecccccd;
    *(undefined4 *)(this + 0x18) = 0xc1f00000;
    local_a0 = &DAT_016128e8;
    uVar19 = RandomRangeFloat(-20.0,20.0);
    *(undefined4 *)(this + 0x14) = uVar19;
LAB_00954570:
    *(undefined4 *)(this + 0x20) = 0x3f800000;
    break;
  case 0xdb:
    local_a0 = &DAT_016128e8;
    uVar19 = Random(2);
    *(undefined4 *)(this + 0x34) = uVar19;
    fVar18 = (float)RandomRangeFloat(70.0,120.0);
    fVar22 = (param_3 * 3.1415927) / 180.0;
    local_94[0] = fVar18;
    fVar21 = cosf(fVar22);
    *(float *)(this + 0x14) = fVar18 * fVar21;
    fVar21 = sinf(fVar22);
    *(float *)(this + 0x18) = fVar21 * fVar18;
    *(undefined4 *)(this + 0x28) = 0x3f000000;
    break;
  case 0xde:
    *(undefined4 *)(this + 0x24) = 0x3e4ccccd;
    *(undefined4 *)(this + 0x28) = 0x3e800000;
    *(float *)(this + 0x20) = param_4 * 0.03125;
    *(int *)(this + 0x38) = (int)param_5;
    break;
  case 0xdf:
    local_a0 = &DAT_016128e8;
    uVar19 = RandomRangeFloat(0.0,360.0);
    *(undefined4 *)(this + 0x1c) = uVar19;
    *(undefined4 *)(this + 0x28) = 0x3f000000;
    *(undefined4 *)(this + 0x20) = 0x3c23d70a;
    *(int *)(this + 0x34) = (int)param_4;
    break;
  case 0xe2:
    local_a0 = &DAT_016128e8;
    pNVar14 = (NetObjectManager *)GetNetObjMgr();
    lVar15 = NetObjectManager::GetObjectByNetID(pNVar14,param_8);
    if (lVar15 == 0) {
      *(undefined4 *)(this + 0x28) = 0;
    }
    else {
      bVar4 = (bool)((char)lVar15 + '\b');
      AvatarRenderData::GetHandSpot(bVar4,0.0);
      AvatarRenderData::GetHandSpot(bVar4,0.0);
    }
    *(undefined4 *)(this + 0x24) = 0x3e4ccccd;
    *(undefined4 *)(this + 0x28) = 0x3e800000;
    *(float *)(this + 0x20) = param_4 * 0.03125;
    uVar19 = Random(0xf);
    *(undefined4 *)(this + 0x34) = uVar19;
    break;
  case 0xe3:
    *(undefined4 *)(this + 0x28) = 0x41200000;
    fVar21 = (param_3 * 3.1415927) / 180.0;
    local_a0 = &DAT_016128e8;
    fVar18 = cosf(fVar21);
    *(float *)(this + 0x14) = fVar18 * param_4;
    fVar18 = sinf(fVar21);
    *(float *)(this + 0x18) = fVar18 * param_4;
    *(undefined8 *)(this + 0x20) = 0x3f8000003e800000;
    pGVar13 = (GameLogicComponent *)GetGameLogic();
    local_198 = param_1;
    fStack_194 = param_2;
    FUN_010edbf8(&local_1a0,"audio/launch.wav",auStack_1a8);
    GameLogicComponent::PlayPositioned(pGVar13,&local_198,&local_1a0);
    puVar10 = (undefined8 *)(local_1a0 + -0x18);
    if (puVar10 == &DAT_016128d0) break;
    piVar17 = (int *)(local_1a0 + -8);
    do {
      iVar5 = *piVar17;
      cVar1 = '\x01';
      bVar4 = (bool)ExclusiveMonitorPass(piVar17,0x10);
      if (bVar4) {
        *piVar17 = iVar5 + -1;
        cVar1 = ExclusiveMonitorsStatus();
      }
    } while (cVar1 != '\0');
LAB_00955490:
    if (iVar5 < 1) {
      operator_delete(puVar10);
    }
    break;
  case 0xe4:
    uVar19 = 0x41200000;
LAB_00953d04:
    *(undefined4 *)(this + 0x28) = uVar19;
    *(undefined4 *)(this + 0x20) = 0x3f800000;
    break;
  case 0xe5:
    *(undefined8 *)(this + 0x24) = 0x3e4ccccd3f800000;
    break;
  case 0xe7:
  case 0x102:
  case 0x110:
    goto switchD_00951bd8_caseD_e7;
  case 0xea:
    local_a0 = &DAT_016128e8;
    pNVar14 = (NetObjectManager *)GetNetObjMgr();
    lVar15 = NetObjectManager::GetObjectByNetID(pNVar14,*(int *)(this + 0x38));
    if (lVar15 != 0) {
      *(float *)(this + 0xc) = *(float *)(lVar15 + 8) + 6.0;
      *(float *)(this + 0x10) = *(float *)(lVar15 + 0xc) + 32.0 + 2.0;
    }
    *(undefined4 *)(this + 0x28) = 0x3f800000;
    *(undefined4 *)(this + 0x20) = 0x3f800000;
    *(float *)(this + 0x24) = param_5;
    uVar19 = RandomRangeFloat(0.0,0.0);
    *(undefined4 *)(this + 0x14) = uVar19;
    uVar19 = RandomRangeFloat(0.0,0.0);
    *(undefined4 *)(this + 0x18) = uVar19;
    break;
  case 0xeb:
    fVar21 = (param_3 * 3.1415927) / 180.0;
    local_a0 = &DAT_016128e8;
    fVar18 = cosf(fVar21);
    *(float *)(this + 0x14) = fVar18 * 30.0;
    fVar18 = sinf(fVar21);
    *(float *)(this + 0x18) = fVar18 * 30.0;
    *(undefined4 *)(this + 0x28) = 0x3f800000;
    *(undefined8 *)(this + 0x20) = 0x3f8000003dcccccd;
    uVar19 = RandomRangeFloat(0.0,360.0);
    *(undefined4 *)(this + 0x1c) = uVar19;
    break;
  case 0xec:
  case 0x101:
    *(undefined4 *)(this + 0x28) = 0x3f000000;
    *(undefined4 *)(this + 0x20) = 0x3f800000;
    fVar21 = (param_3 * 3.1415927) / 180.0;
    *(float *)(this + 0x24) = param_4;
    local_a0 = &DAT_016128e8;
    fVar18 = cosf(fVar21);
    *(float *)(this + 0xc) = param_1 - fVar18 * param_4 * 20.0;
    fVar18 = sinf(fVar21);
    *(float *)(this + 0x10) = param_2 - fVar18 * param_4 * 20.0;
    break;
  case 0xee:
  case 0xfd:
    local_1c8[0] = -param_3;
    local_1c8[2] = 0.0;
    local_1c8[3] = 0.0;
    local_1c8[1] = 250.0;
    local_a0 = &DAT_016128e8;
    fVar18 = (float)AngleBetweenPointsInDegrees(local_1c8 + 2,local_1c8);
    *(float *)(this + 0x1c) = fVar18;
    fVar21 = (fVar18 * 3.1415927) / 180.0;
    fVar18 = cosf(fVar21);
    *(float *)(this + 0x14) = fVar18 * -250.0;
    fVar18 = sinf(fVar21);
    *(float *)(this + 0x18) = fVar18 * -250.0;
    *(undefined4 *)(this + 0x28) = 0x3f000000;
    fVar18 = (float)SinGamePulseByMS(0xfa);
    *(float *)(this + 0x14) = fVar18 + param_3 + *(float *)(this + 0x14);
    fVar18 = (float)SinGamePulseByMS(0xfa);
    fVar18 = fVar18 + param_4 + *(float *)(this + 0x18);
    if (fVar18 <= 0.0) {
      fVar18 = 0.0;
    }
    *(undefined4 *)(this + 0x20) = 0x3f800000;
    *(float *)(this + 0x18) = fVar18;
    *(float *)(this + 0x24) = param_5;
    break;
  case 0xef:
    local_a0 = &DAT_016128e8;
    InitGhostCaptureDockParticle(this,211.2,144.0,local_94);
    break;
  case 0xf0:
    fVar18 = -144.0;
    uVar19 = 0x40d33333;
    uVar20 = 0x44100000;
LAB_00954598:
    *(undefined4 *)(this + 0x28) = 0x3e800000;
    *(undefined4 *)(this + 0x20) = 0x3dcccccd;
    *(undefined4 *)(this + 0x24) = uVar19;
    *(float *)(this + 0x10) = param_2 + fVar18;
    *(undefined4 *)(this + 0x18) = uVar20;
    break;
  case 0xf3:
    goto switchD_00951bd8_caseD_f3;
  case 0xf5:
    local_a0 = &DAT_016128e8;
    uVar19 = RandomRangeFloat(2.5,3.5);
    *(undefined4 *)(this + 0x28) = uVar19;
    *(float *)(this + 0x20) = param_4;
    *(float *)(this + 0x24) = param_5;
    fVar21 = (param_3 * 3.1415927) / 180.0;
    fVar18 = cosf(fVar21);
    *(float *)(this + 0x14) = fVar18 * param_5;
    fVar18 = sinf(fVar21);
    *(float *)(this + 0x18) = fVar18 * param_5;
    break;
  case 0xfe:
    *(undefined4 *)(this + 0x28) = 0x3f800000;
    *(undefined8 *)(this + 0x20) = 0x437f00003f800000;
    break;
  case 0x100:
    *(undefined4 *)(this + 0x1c) = 0;
    fVar18 = param_4;
    local_a0 = &DAT_016128e8;
    if (param_4 == 0.0) {
      fVar18 = (float)RandomRangeFloat(0.5,0.8);
    }
    *(float *)(this + 0x20) = fVar18;
    fVar18 = 1.0;
    if (param_5 != 0.0) {
      fVar18 = param_5;
    }
    *(float *)(this + 0x24) = fVar18;
    *(undefined4 *)(this + 0x28) = 0x3f800000;
    fVar18 = (float)RandomRangeFloat(-5.0,5.0);
LAB_00953fe8:
    fVar18 = fVar18 + param_3;
    fVar21 = fVar18 + 360.0;
    if (0.0 <= fVar18) {
      fVar21 = fVar18;
    }
    if (360.0 <= fVar21) {
      fVar21 = fVar21 + -360.0;
    }
    fVar21 = (fVar21 * 3.1415927) / 180.0;
    fVar18 = cosf(fVar21);
    if (param_8 != 0) {
      param_4 = (float)param_8;
    }
    fVar18 = param_4 * fVar18;
LAB_0095534c:
    *(float *)(this + 0x14) = fVar18;
    fVar18 = sinf(fVar21);
    *(float *)(this + 0x18) = param_4 * fVar18;
    break;
  case 0x10b:
    local_a0 = &DAT_016128e8;
    pNVar14 = (NetObjectManager *)GetNetObjMgr();
    lVar15 = NetObjectManager::GetObjectByNetID(pNVar14,*(int *)(this + 0x38));
    if (lVar15 != 0) {
      fVar21 = *(float *)(lVar15 + 8);
      fVar18 = (float)RandomRangeFloat(-32.0,32.0);
      *(float *)(this + 0xc) = fVar21 + fVar18;
      fVar21 = *(float *)(lVar15 + 0xc);
      fVar18 = (float)RandomRangeFloat(-32.0,0.0);
      *(float *)(this + 0x10) = fVar21 + fVar18;
    }
    *(undefined4 *)(this + 0x28) = 0x3f800000;
    *(undefined4 *)(this + 0x20) = 0x3f800000;
    break;
  case 0x112:
    *(int *)(this + 0x34) = (int)param_5;
switchD_00951bd8_caseD_e7:
                    /* try { // try from 009540d8 to 00a54263 has its CatchHandler @ 00954268 */
    *(undefined4 *)(this + 0x28) = 0x3f400000;
    local_a0 = &DAT_016128e8;
    fVar18 = (float)RandomRangeFloat((float)0x3f666666,1.5);
    *(float *)(this + 0x20) = fVar18 * 0.6;
    fVar18 = (float)RandomRangeFloat(0.3,0.6);
    *(float *)(this + 0x24) = fVar18 * 0.5;
    *(undefined8 *)(this + 0x14) = 0xc1a0000000000000;
    iVar5 = Random(2);
    if (iVar5 == 0) {
LAB_00954130:
      *(undefined4 *)(this + 0x1c) = 0x3f800000;
    }
    else {
      *(undefined4 *)(this + 0x1c) = 0;
    }
    break;
  case 0x11a:
    local_a0 = &DAT_016128e8;
    uVar19 = RandomRangeFloat(0.0,360.0);
    *(undefined4 *)(this + 0x1c) = uVar19;
    *(float *)(this + 0x20) = param_4;
    bVar4 = true;
    if ((param_4 != 2.0) && (bVar4 = false, !NAN(param_4))) {
      bVar4 = param_4 == 1.0;
    }
    uVar19 = 0x3fe00000;
    if (!bVar4) {
      uVar19 = 0x40200000;
    }
    *(undefined4 *)(this + 0x34) = 0;
    *(float *)(this + 0x24) = param_5;
    *(undefined4 *)(this + 0x28) = uVar19;
    if (param_5 == 0.0) {
      fVar18 = (float)RandomRangeFloat(-2.0,-5.0);
      fVar21 = -8.5;
    }
    else {
      fVar18 = (float)RandomRangeFloat(2.0,5.0);
      fVar21 = 8.5;
    }
    *(float *)(this + 0x14) = fVar18 + fVar21;
    fVar18 = (float)RandomRangeFloat(-1.0,-3.0);
    *(float *)(this + 0x18) = fVar18 + -1.5;
    break;
  case 0x11f:
    local_a0 = &DAT_016128e8;
    uVar19 = RandomRange(2,5);
    *(undefined4 *)(this + 0x34) = uVar19;
    puVar3 = local_a0;
switchD_00951bd8_caseD_87:
    local_a0 = puVar3;
    *(undefined4 *)(this + 0x28) = 0x40000000;
    *(undefined4 *)(this + 0x20) = 0x3f800000;
    uVar19 = RandomRangeFloat(0.0,360.0);
    *(undefined4 *)(this + 0x1c) = uVar19;
    *(undefined4 *)(this + 0x24) = 0;
    param_4 = (float)RandomRangeFloat(80.0,200.0);
LAB_009556c0:
    param_3 = (param_3 * 3.1415927) / 180.0;
    local_94[0] = param_4;
    fVar18 = cosf(param_3);
LAB_009556e4:
    fVar18 = param_4 * fVar18;
LAB_009556e8:
    *(float *)(this + 0x14) = fVar18;
    fVar18 = sinf(param_3);
    *(float *)(this + 0x18) = fVar18 * param_4;
    break;
  case 0x120:
    this[0x3c] = (Particle)0x0;
    local_a0 = &DAT_016128e8;
    pGVar13 = (GameLogicComponent *)GetGameLogic();
    local_120 = param_1;
    local_11c = param_2;
    FUN_010edbf8(&local_128,"audio/splat.wav",auStack_130);
    GameLogicComponent::PlayPositioned(pGVar13,&local_120,&local_128);
    if ((undefined8 *)(local_128 + -0x18) != &DAT_016128d0) {
      piVar17 = (int *)(local_128 + -8);
      do {
        iVar5 = *piVar17;
        cVar1 = '\x01';
        bVar4 = (bool)ExclusiveMonitorPass(piVar17,0x10);
        if (bVar4) {
          *piVar17 = iVar5 + -1;
          cVar1 = ExclusiveMonitorsStatus();
        }
      } while (cVar1 != '\0');
      if (iVar5 < 1) {
        operator_delete((undefined8 *)(local_128 + -0x18));
      }
    }
    *(undefined4 *)(this + 0x28) = 0x3f800000;
    uVar19 = RandomRangeFloat(0.5,1.2);
    *(undefined4 *)(this + 0x20) = uVar19;
    *(undefined4 *)(this + 0x24) = 0x3f800000;
    uVar19 = RandomRangeFloat(0.0,360.0);
    *(undefined4 *)(this + 0x1c) = uVar19;
    break;
  case 0x129:
    *(undefined4 *)(this + 0x1c) = 0;
    *(undefined4 *)(this + 0x28) = 0x41700000;
    *(undefined8 *)(this + 0x14) = 0;
    break;
  case 0x12e:
    local_a0 = &DAT_016128e8;
                    /* try { // try from 0095405c to 00a540d7 has its CatchHandler @ 0095405c
                       catch() { ... } // from try @ 0095405c with catch @ 0095405c
                       catch() { ... } // from try @ 00954264 with catch @ 0095405c */
    pNVar14 = (NetObjectManager *)GetNetObjMgr();
    lVar15 = NetObjectManager::GetObjectByNetID(pNVar14,*(int *)(this + 0x38));
    if (lVar15 != 0) {
      fVar18 = 16.0;
      if (*(char *)(lVar15 + 0x158d) == '\0') {
        fVar18 = -16.0;
      }
      *(float *)(this + 0xc) = *(float *)(lVar15 + 0x1558) + fVar18;
      *(undefined4 *)(this + 0x10) = *(undefined4 *)(lVar15 + 0x155c);
    }
    *(undefined4 *)(this + 0x34) = 0;
    *(undefined4 *)(this + 0x28) = 0x3f800000;
    *(undefined4 *)(this + 0x20) = 0;
    uVar19 = RandomRangeFloat(-10.0,10.0);
    *(undefined4 *)(this + 0x14) = uVar19;
    uVar19 = RandomRangeFloat(-10.0,10.0);
    *(undefined4 *)(this + 0x18) = uVar19;
  }
switchD_00951bd8_caseD_17:
  if ((undefined8 *)(local_a0 + -0x18) != &DAT_016128d0) {
    piVar17 = (int *)(local_a0 + -8);
    do {
      iVar5 = *piVar17;
      cVar1 = '\x01';
      bVar4 = (bool)ExclusiveMonitorPass(piVar17,0x10);
      if (bVar4) {
        *piVar17 = iVar5 + -1;
        cVar1 = ExclusiveMonitorsStatus();
      }
    } while (cVar1 != '\0');
    if (iVar5 < 1) {
      operator_delete(local_a0 + -0x18);
    }
  }
  if (lVar2 == local_88) {
    return;
  }
                    /* WARNING: Subroutine does not return */
  __stack_chk_fail();
switchD_00951bd8_caseD_f:
  local_a0 = puVar3;
  fVar21 = (param_3 * 3.14159) / 180.0;
  *(uint *)(this + 0x34) = (uint)((param_7 | 0x20) == 0xbc);
  *(undefined4 *)(this + 0x28) = 0x3e800000;
  *(undefined4 *)(this + 0x20) = 0x3f800000;
  fVar18 = cosf(fVar21);
  fVar18 = param_4 * 4.0 * fVar18;
  *(float *)(this + 0x14) = fVar18;
  fVar21 = sinf(fVar21);
  fVar21 = fVar21 * param_4 * 4.0;
  *(float *)(this + 0x18) = fVar21;
  if (param_7 == 0xcf) {
    *(float *)(this + 0x14) = fVar18 + fVar18;
    *(float *)(this + 0x18) = fVar21 + fVar21;
    *(undefined4 *)(this + 0x28) = 0x3e000000;
    *(undefined4 *)(this + 0x1c) = 0;
  }
  else if (param_7 == 299) {
    iVar5 = rand();
    *(float *)(this + 0x24) = (float)(iVar5 % 3);
  }
  else if (param_7 == 0xda) {
    *(float *)(this + 0x2c) = fVar18;
    uVar19 = RandomRangeFloat(0.0,360.0);
    *(undefined4 *)(this + 0x1c) = uVar19;
  }
  goto switchD_00951bd8_caseD_17;
}
