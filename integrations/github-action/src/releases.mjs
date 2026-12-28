// SPDX-License-Identifier: MIT
// The qrscan releases this action installs without being told a checksum. Each value is copied
// from the release manifest of the engine repository (distribution/releases/vX.Y.Z.json), which
// records the published SHA256SUMS file and every archive. The staging program checks that this
// table still equals that manifest before it writes the action's repository, so a version lists
// every archive its release publishes: the two musl archives of every version since 0.12.0
// are pinned, although targetFor() only chooses glibc archives on Linux.
export const REPOSITORY = 'qrcode-ai-com/qrcode-barcode-scanner-rust';
export const DEFAULT_VERSION = '0.16.0';

export const RELEASES = Object.freeze({
  '0.16.0': Object.freeze({
    tag: 'v0.16.0',
    sums: '10747644a899eb3638b81bd3743d45ef8f8ee2dcc86212b2a9d2079018735fab',
    archives: Object.freeze({
      'aarch64-apple-darwin': Object.freeze({
        sha256: 'f5def1f09390205526b7bfeaa293b1a09617ae40a2d81102c2a7e11d8c465a92',
        executable: 'a4c857c9801e3e8cbdbb18878e759af618bb571e2c0dfa953d04e2fe85812309',
      }),
      'aarch64-unknown-linux-gnu': Object.freeze({
        sha256: 'e3628db2a986eb91b46fcf2319c0c7cd6103287331cb96453f5e022cc73aa9c4',
        executable: '29d4e315a9ede0e08405388cff9292fe2afbc504f94a242b0033fc399d89fb78',
      }),
      'aarch64-unknown-linux-musl': Object.freeze({
        sha256: '9d0ffffccede43e69a1e48b7e7d645b48dfef281087b4cc00293d196dd058757',
        executable: 'ca3cff8ec4f3320ff56dfed1e359226424c5c4c0fe10fab70097901ef50e6299',
      }),
      'x86_64-apple-darwin': Object.freeze({
        sha256: 'd646491dba7425cdb21a6a8372207edb0ff06744a6a6b5efec663cea09d075df',
        executable: '4a821ca522b419420f3e32269b502cbff655df00ca99d785a801411896253eb8',
      }),
      'x86_64-pc-windows-msvc': Object.freeze({
        sha256: 'fcef7e012267587512e69d3a749ba08caecfaa9d563317f0ad538efdb01063e3',
        executable: '9e478d2af61f554904df368bdf8c009743c847dc37c8379c661119ddf90ffa15',
      }),
      'x86_64-unknown-linux-gnu': Object.freeze({
        sha256: '59a69409d173e1e56add1adf4bf9979e906c8884ae4825a88b6239c3c0da0025',
        executable: 'f8844a3f56f688de768c5f6b4ffc8d56ea43ea4a544e3e565ffcca66d9799659',
      }),
      'x86_64-unknown-linux-musl': Object.freeze({
        sha256: 'cd1fda495d94f433b495601a2b1e18d76f09251c0331eab8adc69f64324bb349',
        executable: '9bf7ee1949cd78c68f0dcf86ad5a082197b3197dc13eb9c3f568471fbdfcc433',
      }),
    }),
  }),
  '0.15.0': Object.freeze({
    tag: 'v0.15.0',
    sums: 'f0f2286d23986ddd063c5a684de52596ff11327d119afc306a45b6adef9d250d',
    archives: Object.freeze({
      'aarch64-apple-darwin': Object.freeze({
        sha256: '3ab422ae8dc89148dfea0bfea6811406e42972c45f2af099ee0fa92fbc077d57',
        executable: '20c7f14fe278f3def8ce03ebc03af9a37a8af5a7b8070c8ee3cb9a3580b371cd',
      }),
      'aarch64-unknown-linux-gnu': Object.freeze({
        sha256: 'eb2b2fb096125c97ac1aca24c8bd7321d458388e121c6d8d23171ab2014be968',
        executable: 'd1f9ce3e520b9776f2845d4989f4f1c8bfb63f2520b6395ad7338531a75eca80',
      }),
      'aarch64-unknown-linux-musl': Object.freeze({
        sha256: '996de53647b4305d09a0a058b5b75c9a311310921a0abac7c5f4f5d3ea73f509',
        executable: '1e59d14b7fbeffa0498715d05db1dd49f1b98b2db06abe5df71fbd708ecec1d7',
      }),
      'x86_64-apple-darwin': Object.freeze({
        sha256: '3dd38bc0bf9431bc26ec2185950a7c3d0841cc98e4b38cf077853b37228c0990',
        executable: '78d23409085c815ba20fe9c924d970c1ac355f21d0a4e631776475cb35d89e27',
      }),
      'x86_64-pc-windows-msvc': Object.freeze({
        sha256: 'bb5caac51ea350e5306912a124298c60e868984d468ea13dcc60ebdfac088686',
        executable: 'c2ee5912e45c2927b0e8434d7a978f18c426a34826a6f27eae871782736f68e0',
      }),
      'x86_64-unknown-linux-gnu': Object.freeze({
        sha256: 'f9d4b6c0bdf707cf36b7949f1c410238a5fdf03ba9be90752a130a0bee1dc692',
        executable: 'efab1d597e55c2eda3c3250d48751ab22df3b55c8178d9f75f960af0b0953f73',
      }),
      'x86_64-unknown-linux-musl': Object.freeze({
        sha256: 'aac91985bc4824ceaf617647601f95e313f01aad5d36fe34c87794df65a932d4',
        executable: 'f24f82ebbc1da3c5baa84ee06e576559801f7f75b47f1aad7200ad8fcce57f8c',
      }),
    }),
  }),
  '0.14.2': Object.freeze({
    tag: 'v0.14.2',
    sums: 'ca865ef1d709a0c3c92fb7de5fcfa7d143ca84a1854fe7884b7202ce0029ef92',
    archives: Object.freeze({
      'aarch64-apple-darwin': Object.freeze({
        sha256: 'ba5b70289e817dc534920c8f3bb76752457c9a223f6314976e461139883e6c16',
        executable: 'ae0710343edb61cf509fd4a04487dbc188d129b0db9de9aa7a0efa23f7fc979f',
      }),
      'aarch64-unknown-linux-gnu': Object.freeze({
        sha256: '9a8b93732e1ec3f401e4db0ff61c61b7146e8d80d2c46eeafd524372f7673fd7',
        executable: 'd286738b5baf87a0410624966cc93699310801661502d242a0f54f18644858f4',
      }),
      'aarch64-unknown-linux-musl': Object.freeze({
        sha256: 'ab232938798f35fbe4a171e149728abd790590a2ef6b146cb7bb1269c826f1d3',
        executable: '9346f1c567be1fb049608e8ce21f8b3bcae6ffbca69a922ff1967bb1108c0750',
      }),
      'x86_64-apple-darwin': Object.freeze({
        sha256: 'c81c0d2917271ee93faf1b386b326929782cc3537c26ce8fa3a73dfa9b3aa007',
        executable: '25fa61158acdbe9d5af3e3d79e9d5601dd4f35d614b08082a89f9c0729b4b63f',
      }),
      'x86_64-pc-windows-msvc': Object.freeze({
        sha256: '9a8c5a1614551c26964806f793f87a8f8d1c8c385f8bb754703196a041d1fcca',
        executable: 'f1c796405e989e4dfaf3eeec526442435e56b2da852264a97459901336bcf962',
      }),
      'x86_64-unknown-linux-gnu': Object.freeze({
        sha256: 'e05d791f4671bc94793cb7549f4b985d2baede57fd6adcb6e2c6141212de6dc6',
        executable: '3812e0bd9c9cbee17a46464b81b412816895b25d9be215740d5416b865314ef9',
      }),
      'x86_64-unknown-linux-musl': Object.freeze({
        sha256: '4db44553b35210e564843cff14e2ceabd0c5d879cde6dbf3b6c6f928eff43f69',
        executable: 'f36a46d358f1ba7a835e16026934ea8a1524d252ba65dfa214ee65beca00e196',
      }),
    }),
  }),
  '0.14.1': Object.freeze({
    tag: 'v0.14.1',
    sums: '1e76d0efa9149e7765c80a070b164c71a7f792c2adf98f0e428669812358978e',
    archives: Object.freeze({
      'aarch64-apple-darwin': Object.freeze({
        sha256: 'ec703aaa640e5ed0c20f9d7e5ae6c838dd19ab2ca3a451d2bc3094e2a5b7f38c',
        executable: 'e42d4692f5292bda47a62b5fbc4fde1dbb1361f9d41f2a0a39251964de5b7861',
      }),
      'aarch64-unknown-linux-gnu': Object.freeze({
        sha256: 'eef1c4304606d514175b78db99c20181ca45a90af8eb480956e52cf50f3b52d4',
        executable: '0f90f5350431f4c8874bdd0620e525ac6c55c3f78433e70719e015e45342831e',
      }),
      'aarch64-unknown-linux-musl': Object.freeze({
        sha256: '5ece22a16ee7d63f239d9e96042efd961d207532120f75dffa35723b8ae5f4cb',
        executable: '81d1fc6c0076ae57d29c2a3b6a6e78ace04e9150667424c60e6d73281b9c2b27',
      }),
      'x86_64-apple-darwin': Object.freeze({
        sha256: '3d3737b6c60e5dfecda1cce8d70086024f7f2468f61388150d54aadc4f21bca9',
        executable: 'f1b0e59febe55745e468e37485b4b4f20005adfd6f1a81cf59cde7f4f7ba0b32',
      }),
      'x86_64-pc-windows-msvc': Object.freeze({
        sha256: '5d948b3b6cf97aed4ee6c7c7029820921688ada11f0ce8c1ee22a97b985ec30a',
        executable: '8a87e96ac27f68cce7b389ee62821bbab1e485763e0a909a8baaaa358543a663',
      }),
      'x86_64-unknown-linux-gnu': Object.freeze({
        sha256: 'd462930655c196faaa218048f84ede3a805adab49bc434e77b199f50d775e875',
        executable: 'a90c4c28e6e86e93e85b7bb21814fcb4822c7dfb98e431a0b4e9d8c86ef32a69',
      }),
      'x86_64-unknown-linux-musl': Object.freeze({
        sha256: '80bdc8f0c713c3f77ab3516289cd4a06d5563cef2a72f0855cae8e95e627a686',
        executable: 'e8e0527dafad88e9431cdecb330913381eebfa08fe543ba9e3fb380d7461c76b',
      }),
    }),
  }),
  '0.14.0': Object.freeze({
    tag: 'v0.14.0',
    sums: '27e5b2c0cc8795ea51e9cb6d0846fcb358311ec097d7fa00e0804b95410a3e54',
    archives: Object.freeze({
      'aarch64-apple-darwin': Object.freeze({
        sha256: '702b4eb44d7eaa09fa7edb77e4b325942b0958317e47f19700b434525e09d200',
        executable: 'cf174ed0cdbacfc4ecb11d5ebb38b916221505cd18b67a7e34f224c56b4c96ec',
      }),
      'aarch64-unknown-linux-gnu': Object.freeze({
        sha256: 'e491f655847890100e7ea4f163d3051763774ad5e9221ee1894c6b2e0f64500b',
        executable: '112a0a77167422b1deef26cba21da6813d8ac03a207586c10761e9b55b82fdce',
      }),
      'aarch64-unknown-linux-musl': Object.freeze({
        sha256: '0ac1c5a1cdb7ac1ef4fa652e71bf2e3e97d624162cc176034a3584438aeae247',
        executable: '3483d5582d2ba35f851bb5988d73ceebdb4e20eec521da18606d6a769fc52b14',
      }),
      'x86_64-apple-darwin': Object.freeze({
        sha256: 'fe0f37870a83d3ecdf1ef8e2569cf009160fc2d0edea3764bef84e548a22c95c',
        executable: '3700de5649563a71c6db6c5de76fc662f1b2f86182e73e003925559d15cc8d99',
      }),
      'x86_64-pc-windows-msvc': Object.freeze({
        sha256: 'f020e2b66123eeb1ad4d83f3094c52f9ab8dab7dd29c9cb255e7374204c90b02',
        executable: '48b24b01b42ca86cbdd6f219f82a89954f1d6d5a7019f1d3c95cebcac2598cc3',
      }),
      'x86_64-unknown-linux-gnu': Object.freeze({
        sha256: '009bb8400c5bf9838794d221c139da22663a6478ad4316e6021fcea689eaaacb',
        executable: 'aeb125a2f3b2aeae7dc1e7da71130a8165c71437b293c372e9c6c3dc28acb850',
      }),
      'x86_64-unknown-linux-musl': Object.freeze({
        sha256: 'b184700cd3e5e01e22cc1b5e8fc6c331caf9cf615402f5677ee4390186c190d5',
        executable: 'b51a3ba3b98131a6039cb3198ae427aa5cef316c17d799ced316abd76312b03f',
      }),
    }),
  }),
  '0.13.0': Object.freeze({
    tag: 'v0.13.0',
    sums: 'd16017ca333a430863478b33f8fda931c2edb94441356d06ccd73a5f477634f2',
    archives: Object.freeze({
      'aarch64-apple-darwin': Object.freeze({
        sha256: '82467e7cde4b5fdc447075e5a143f2bcb042d5450f36e220de0778b9d968610b',
        executable: '98f0d717171a27fa6b1f5b8577d9f5b2b7da240cfe908742397e5a116ed35737',
      }),
      'aarch64-unknown-linux-gnu': Object.freeze({
        sha256: '3b25bb544b3f444c45720b60fd4bdd87c5652cc39e21a4383f9da6bdb602daea',
        executable: 'aad0b5c8e231af554454bd0a7d00a5dbbed11c5ab21b5246c7c04ec0607006dd',
      }),
      'aarch64-unknown-linux-musl': Object.freeze({
        sha256: '1d2e80d526a00374e4b18a9e743c8d151f09daf8b2df732bdb527ddf7df9357b',
        executable: '36887e5a95e4d5fe49442620218aa6b8089df0afacc7fb7c960630a2cea00f58',
      }),
      'x86_64-apple-darwin': Object.freeze({
        sha256: '0f4ec7a3a1a84d14127a2dae34d48967f24c73640cd5877de41b3ccb464dfa4e',
        executable: '890718f7fbfd05170c2544b98161f0bd92c6ec361777724e783b519fe310ace3',
      }),
      'x86_64-pc-windows-msvc': Object.freeze({
        sha256: 'c5e8e0ad6d120dcb582649ca3622e3ffeee2c9fc07847dbf72d6737a8e094a25',
        executable: '9bf8fc3af52ce8c61e2639b6838eb85598973ab730b53bc27862f24f9ee73d2a',
      }),
      'x86_64-unknown-linux-gnu': Object.freeze({
        sha256: '97faaccc9ab0bdca5059c285538debfa41ca8bdaf92acc146efd138b35411265',
        executable: '067af1ad219ab3bd546a62b051c5638e71c3acd6f5c6cb02be837451d3f09cdb',
      }),
      'x86_64-unknown-linux-musl': Object.freeze({
        sha256: '09e3cc2ef5fa6ec4333ff9944bc0c22a2c1472490667caa464572565b3c2e697',
        executable: 'ab42b7d5cb0488f01357db88a6c0ea44de49a6cb290d62d97ae099b0e49f165d',
      }),
    }),
  }),
  '0.12.3': Object.freeze({
    tag: 'v0.12.3',
    sums: '2cfd1dc284519665cfd8ede212879743a38e75deb985e67be499cfae711c78a2',
    archives: Object.freeze({
      'aarch64-apple-darwin': Object.freeze({
        sha256: '107c45facc2aae95c745076a88e09f5ad3ad6eef1d6cbff7de8e0e93495cd361',
        executable: '9dffa08140fe24850aa2acf6c0e978ba4d187573f25c6eb7aeba01093895596e',
      }),
      'aarch64-unknown-linux-gnu': Object.freeze({
        sha256: '34b395dcd8a845acec2808a5b5734d8f7fa9004cea1e3b1a213c5e0a52c33998',
        executable: '4cb70c429adbc3208091876b5968c1200c89ff7a3242983a8b4c5d3efa03ccb7',
      }),
      'aarch64-unknown-linux-musl': Object.freeze({
        sha256: 'a54e2c74e99d74b1e61ce36ee4db19c2fd450e352d8ffe38131b3673920b8aae',
        executable: '88200fc965c185fc432c3d453bc8eb66e20f0e5684dcf4e378606f7314082530',
      }),
      'x86_64-apple-darwin': Object.freeze({
        sha256: '9677ce490b534cf301a256c5b57bb9868ea708463ce3c052197162b9d14162df',
        executable: '728008c757c1928e66d5c852a8e7c68e76f12c469619e2e6700a388699af0e3b',
      }),
      'x86_64-pc-windows-msvc': Object.freeze({
        sha256: '5ba12ddb907c5dbc9bdc369de91600dc6821a082b09521e87cfec99c3bdb4ed8',
        executable: 'df0153332af0a15b63fb2af5deda4978521084e303ee4d6ed5cce3ec11f3348c',
      }),
      'x86_64-unknown-linux-gnu': Object.freeze({
        sha256: 'c4d8126e84bb295b895f14b9050de6a1a670a6623cc1bd8fd62199647a7c9a03',
        executable: '96ab5c6460962fcab9572a54eaf3a9e5f15dd51f26b06de434fe710c32437518',
      }),
      'x86_64-unknown-linux-musl': Object.freeze({
        sha256: 'e4e98b0080e0924627bfef1b7d0e7da8d49baad3c9a35ad493caf0f0606b7250',
        executable: 'd4817dab257630bdffcb86cd237afeed104fa1b123d82301b23fe5d0b3fb4d93',
      }),
    }),
  }),
  '0.12.1': Object.freeze({
    tag: 'v0.12.1',
    sums: '9bd29f8aa586dcafefd6cf6e29c2f4ae7a42240a243665d51f90cea0294bd055',
    archives: Object.freeze({
      'aarch64-apple-darwin': Object.freeze({
        sha256: '8d9608bcd7680c1e6a40625c2764b66fc2922e3da92b5dabc21d4238bb145af0',
        executable: 'bc1346cabf47be1514af9802a1daa5cd4d9fe74c28162062f0869e903c56c6d5',
      }),
      'aarch64-unknown-linux-gnu': Object.freeze({
        sha256: 'ba2af3b5304b0756ba172d38ce9f839fc3b668c38d4a7ab49b719e5f0cfd5789',
        executable: 'b0ab8be5e1f80c272aaebeb3bfa4423d0558001d8329ccae0c0ebf0d5249d09b',
      }),
      'aarch64-unknown-linux-musl': Object.freeze({
        sha256: '55712a2777f3921df033fd2aa7a1ac921c5fcfe5ade779e4eea6031980716774',
        executable: '0294a2e1f250753253b2edf0df32751057806a2da6f4b570594644afc944a011',
      }),
      'x86_64-apple-darwin': Object.freeze({
        sha256: 'b8fbd821aae6a0969940aab169befd525755fe834018ced8969328629097fe80',
        executable: '4f9b60c7c444fbd4dae1b0273f840074c9e49e8e0502cc1df9c258bb542a1bd8',
      }),
      'x86_64-pc-windows-msvc': Object.freeze({
        sha256: '0b75043f656ed534a0db50e7bc97dfe714d193f285b970b77866dec15c12b2fc',
        executable: '65f53ad3b24363d3740a4e134f3cf7feb92a8f991ea70ed8729daa06c3e83f04',
      }),
      'x86_64-unknown-linux-gnu': Object.freeze({
        sha256: '5e99d584447b03eef3818e14034c12ad09c88f31f8535b5929b0b846203a0665',
        executable: 'dfbe10313047de7303c2df38f61160e06c9ee3a8c5eaa3b26c6c94cffc7580de',
      }),
      'x86_64-unknown-linux-musl': Object.freeze({
        sha256: '0c51ca4a90afbbb110bb14fe850150d2ac661111df0c4070eca157f0d865becf',
        executable: '969c37e38876b854ebb16376cf8fda24649b91cff8f433ce6e161b3c7314e29e',
      }),
    }),
  }),
  '0.12.0': Object.freeze({
    tag: 'v0.12.0',
    sums: 'f3d7027a558992f9c07232110d06ee3c07e84d877120165b0e072429cb486691',
    archives: Object.freeze({
      'aarch64-apple-darwin': Object.freeze({
        sha256: 'b241f7bc982079971de99213dea2c06a7a7e5d5eac60d3a6d20faf2719a9a2d5',
        executable: '373b4247c8333b1f56e5c2ac065a60631dde7806a59145e866bf854c8f43e437',
      }),
      'aarch64-unknown-linux-gnu': Object.freeze({
        sha256: '17512dea779823b0ab26e1556966c9ac6d8be0d544a99dbbb43edc4b47d57d6a',
        executable: 'e400b7464357f35d43bae7172d5408a5e412fbd90a371577baca9473746fbe55',
      }),
      'aarch64-unknown-linux-musl': Object.freeze({
        sha256: 'ab110deb5861ed4350cea38f29c0649ca219495b99b67913590d5d732c105ab8',
        executable: 'acb565fd3a785852fc9b345bce1e766dbdbc6ff7c788711ae71ed6505873aab4',
      }),
      'x86_64-apple-darwin': Object.freeze({
        sha256: 'd55212871b5f08eb039c6c82280287e833b7662c3ec5227d4357f623014b8a74',
        executable: '539c50979ba436eade9de7cc79e821bbbfc563950c5025b5ea556ac7eb2017c0',
      }),
      'x86_64-pc-windows-msvc': Object.freeze({
        sha256: 'f3013cd6722bdcd3c2df6a58acd4e3801af2b34e877e132a1242dc3816021886',
        executable: '03f673307c3a399c30fecbcaa1047b00ed755d4d29b62dda73c559b5d688207d',
      }),
      'x86_64-unknown-linux-gnu': Object.freeze({
        sha256: '1e6aea17507d22b13a370de3531697264dc748f34a1039425e892c3ee008217c',
        executable: 'cbc1ac6456a0a791ae636da55388f981dcbd740081af79abb680c3a876be5357',
      }),
      'x86_64-unknown-linux-musl': Object.freeze({
        sha256: 'a3d0c5c8b29e951a2294b96650af7e711db7e73b43d481d1e3e38d5323576f3a',
        executable: 'f700f37a92dd03384e24aeb4b232f01388a7f75b1547a11c88bb3215c01897da',
      }),
    }),
  }),
  '0.11.0': Object.freeze({
    tag: 'v0.11.0',
    sums: '1b3263cf6c29af99fbcf9cc3f82e32febc7e598638292685fcd57c0656cc911e',
    archives: Object.freeze({
      'aarch64-apple-darwin': Object.freeze({
        sha256: 'fed588c3073661f0a3400c91fdb4924a3ba02bc7142206a87b68056c3c7018d2',
        executable: '18ca8f9fd1cd9b0c1830bc47fced8d83e388eba0f3ed0cbc767e3edc313db68c',
      }),
      'aarch64-unknown-linux-gnu': Object.freeze({
        sha256: 'd5b5eff8ed336ef82a76865fd16e9a087afd5b1574b537747aea6d105ae7c5aa',
        executable: 'd010a03064011f8775fc6f0add357cbbc634366d4b96dc0b892ab2c6047b271a',
      }),
      'x86_64-apple-darwin': Object.freeze({
        sha256: 'a2e367340e7736b782da549acaf412a17f4acc1817500a97e70f70d0c2519d0d',
        executable: '01ceb5912ef8ea5c6ea4727c8d619a437209e996bd8e77ed82567d0fcfb68d26',
      }),
      'x86_64-pc-windows-msvc': Object.freeze({
        sha256: '6c8771c2d225abb7b4ce75f073a86aa118bf6537f6824706628b81584a81ede7',
        executable: '69381d512c72e0a5a2db8596e51a3d405eebd4f00a37a9e68faa2ed7b845531f',
      }),
      'x86_64-unknown-linux-gnu': Object.freeze({
        sha256: 'b7c6669e332c7cc688228077b70d87f52154052e345992bd358aad6d6c7d3298',
        executable: '77965589784699138d2b512f94067528eba552536160560daed191de824ea01c',
      }),
    }),
  }),
});
