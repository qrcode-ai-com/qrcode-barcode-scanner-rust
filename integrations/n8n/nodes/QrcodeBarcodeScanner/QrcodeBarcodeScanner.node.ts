// SPDX-License-Identifier: MIT
import type {
	IBinaryData,
	IDataObject,
	IExecuteFunctions,
	INodeExecutionData,
	INodeType,
	INodeTypeDescription,
} from 'n8n-workflow';
import { NodeConnectionTypes, NodeOperationError } from 'n8n-workflow';
import { DEFAULT_BUDGET_MS, ENGINE_VERSION, LIMITS, scanImage, summarize } from './scanCore';

interface ScanNodeOptions {
	budgetMs?: number;
	includeReport?: boolean;
}

export class QrcodeBarcodeScanner implements INodeType {
	description: INodeTypeDescription = {
		displayName: 'QR Code & Barcode Scanner',
		name: 'qrcodeBarcodeScanner',
		icon: { light: 'file:qrcodeBarcodeScanner.svg', dark: 'file:qrcodeBarcodeScanner.dark.svg' },
		group: ['transform'],
		version: [1],
		subtitle: '={{"Profile: " + $parameter["profile"]}}',
		description: 'Read QR codes and barcodes in images, locally, with no API key',
		defaults: {
			name: 'QR Code & Barcode Scanner',
		},
		inputs: [NodeConnectionTypes.Main],
		outputs: [NodeConnectionTypes.Main],
		usableAsTool: true,
		properties: [
			{
				// The one operation. It gives n8n the label of the action in the nodes panel. The scan does
				// not read it, so a workflow saved before the field existed runs as it did.
				displayName: 'Operation',
				name: 'operation',
				type: 'options',
				noDataExpression: true,
				default: 'scan',
				options: [
					{
						name: 'Scan Image',
						value: 'scan',
						action: 'Read QR codes and barcodes in an image',
						description: 'Return the text, the format and the exact bytes of each code in the image',
					},
				],
			},
			{
				displayName: 'Input Binary Field',
				name: 'binaryPropertyName',
				type: 'string',
				default: 'data',
				required: true,
				hint: 'The name of the input binary field that holds the image',
				description: 'PNG, JPEG, WebP or GIF image bytes, at most 8 MiB and 4096 pixels per side. An expression can also give the image itself, from an earlier node.',
			},
			{
				displayName: 'Profile',
				name: 'profile',
				type: 'options',
				default: 'fast',
				options: [
					{
						name: 'Fast',
						value: 'fast',
						description: 'The default. Decode every code and give a reduced QR score.',
					},
					{
						name: 'Frame',
						value: 'frame',
						description: 'Decode every code without scoring',
					},
					{
						name: 'Full',
						value: 'full',
						description: 'Decode every code and give the full QR score, which takes longer',
					},
				],
			},
			{
				displayName: 'Output',
				name: 'output',
				type: 'options',
				default: 'image',
				options: [
					{
						name: 'One Item per Image',
						value: 'image',
						description: 'Return the decoded texts, the codes and the report of each image',
					},
					{
						name: 'One Item per Code',
						value: 'code',
						description: 'Return one item for each decoded code. An image without a code returns no item.',
					},
				],
			},
			{
				displayName: 'Options',
				name: 'options',
				type: 'collection',
				placeholder: 'Add option',
				default: {},
				options: [
					{
						displayName: 'Budget (Ms)',
						name: 'budgetMs',
						type: 'number',
						default: DEFAULT_BUDGET_MS,
						typeOptions: { minValue: 0, maxValue: LIMITS.budgetMs },
						description:
							'How long one image may take, in milliseconds. Without this option it is 60000. 0 removes the limit: use it only for images you trust.',
					},
					{
						displayName: 'Include Report',
						name: 'includeReport',
						type: 'boolean',
						default: true,
						description:
							'Whether to add the complete scanner report to each image item, with scores, locations and trace',
					},
				],
			},
		],
	};

	async execute(this: IExecuteFunctions): Promise<INodeExecutionData[][]> {
		const items = this.getInputData();
		const returnData: INodeExecutionData[] = [];

		for (let i = 0; i < items.length; i++) {
			try {
				// A field name, or the image itself when an expression points to an earlier node. An AI
				// Agent gives its tools no image, so this is how the node reads one as a tool.
				const binaryPropertyName = this.getNodeParameter('binaryPropertyName', i) as string | IBinaryData;
				const profile = this.getNodeParameter('profile', i) as string;
				const output = this.getNodeParameter('output', i) as string;
				const options = this.getNodeParameter('options', i, {}) as ScanNodeOptions;
				const binary = this.helpers.assertBinaryData(i, binaryPropertyName);
				const bytes = await this.helpers.getBinaryDataBuffer(i, binaryPropertyName);
				const report = await scanImage(bytes, { profile, budgetMs: options.budgetMs });
				const summary = summarize(report);
				if (summary.warning) {
					this.addExecutionHints?.({ message: `Image ${i + 1}: ${summary.warning}`, type: 'warning', location: 'outputPane' });
				}
				const image: IDataObject = {
					fileName: binary.fileName ?? null,
					mimeType: binary.mimeType,
					field: typeof binaryPropertyName === 'string' ? binaryPropertyName : null,
				};

				if (output === 'code') {
					// Without a code there is no item to carry `complete`: the image would pass for a blank one.
					if (summary.warning && summary.count === 0) {
						throw new NodeOperationError(this.getNode(), `${summary.warning} [QRSCAN_BUDGET_REACHED]`, { itemIndex: i });
					}
					summary.codes.forEach((code, index) => {
						returnData.push({
							json: { ...code, index, image, complete: summary.complete, ...(summary.warning ? { warning: summary.warning } : {}) } as IDataObject,
							pairedItem: { item: i },
						});
					});
					continue;
				}

				const json: IDataObject = {
					texts: summary.texts,
					codes: summary.codes as unknown as IDataObject[],
					count: summary.count,
					complete: summary.complete,
					...(summary.warning ? { warning: summary.warning } : {}),
					profile,
					engine: ENGINE_VERSION,
					image,
				};
				if (options.includeReport !== false) json.report = report as unknown as IDataObject;
				returnData.push({ json, binary: items[i].binary, pairedItem: { item: i } });
			} catch (error) {
				const code = (error as { code?: string }).code;
				const failure = new NodeOperationError(this.getNode(), error as Error, {
					itemIndex: i,
					description: code ? `Scanner error ${code}` : undefined,
				});
				if (this.continueOnFail()) {
					// n8n sends an item that carries `error` to the error output ("Continue (using error
					// output)") and sets its json to `{ error: message }`. The message ends with the
					// engine code, such as [QRS-001].
					returnData.push({ json: { error: failure.message }, error: failure, pairedItem: { item: i } });
					continue;
				}
				throw failure;
			}
		}

		return [returnData];
	}
}
